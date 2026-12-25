package app.blitzblitz

import android.annotation.SuppressLint
import android.app.Activity
import android.app.AlarmManager
import android.app.KeyguardManager
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.SharedPreferences
import android.media.AudioAttributes
import android.net.Uri
import android.os.Build
import android.os.PowerManager
import android.provider.Settings
import android.util.Log
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import app.tauri.annotation.Command
import app.tauri.annotation.TauriPlugin
import app.tauri.notification.NotificationStorage
import app.tauri.notification.TauriNotificationManager
import app.tauri.plugin.Invoke
import app.tauri.plugin.Plugin
import com.fasterxml.jackson.databind.ObjectMapper
import com.google.android.material.dialog.MaterialAlertDialogBuilder
import org.json.JSONObject

/**
 * Đặt giờ các lời nhắc và hiện thẻ khi tới giờ. Nhắc gì, lúc nào là do Rust tính (`phone.rs`).
 *
 * Thẻ phủ cả màn hình (`RemindActivity`) đi hai đường: máy đang khóa hay tắt màn hình thì nhờ thông báo toàn màn hình;
 * đang dùng app khác thì tự mở, được nhờ quyền "Hiển thị trên ứng dụng khác". Thiếu quyền đó thì chỉ có thông báo.
 */
object Reminders {
  /** Một lời nhắc dạng JSON, đi kèm Intent. */
  const val BELL = "app.blitzblitz.BELL"
  private const val CHANNEL = "reminder"
  /** Lời nhắc trong giờ im lặng. Tiếng và rung là của kênh, không tắt được trên từng thông báo, nên cần kênh riêng. */
  private const val QUIET = "reminder_quiet"
  private const val LOG = "BlitzRemind"

  /** Cùng một việc ở cùng một giờ là cùng một lời nhắc. */
  fun tag(bell: JSONObject) = "${bell.getString("id")}@${bell.getLong("at")}"

  /** Thay trọn danh sách đã đặt lần trước bằng `bells`. */
  @Synchronized
  fun set(context: Context, bells: JSONObject) {
    val prefs = context.getSharedPreferences("reminders", Context.MODE_PRIVATE)
    forgetPlugin(context, prefs)
    val alarms = context.getSystemService(AlarmManager::class.java)
    for (n in 0 until prefs.getInt("set", 0)) {
      alarm(context, n, null, PendingIntent.FLAG_NO_CREATE)?.let {
        alarms.cancel(it)
        it.cancel()
      }
    }
    channels(context, bells.getString("channel"), bells.getString("quiet"))
    val full = bells.getBoolean("full")
    val exact = Build.VERSION.SDK_INT < Build.VERSION_CODES.S || alarms.canScheduleExactAlarms()
    val list = bells.getJSONArray("set").objects()
    list.forEachIndexed { n, bell ->
      val at = bell.getLong("at")
      // Giờ đã qua thì Android kêu ngay, thành nhắc hai lần.
      if (at <= System.currentTimeMillis()) return@forEachIndexed
      bell.put("full", full)
      val ring = alarm(context, n, bell, PendingIntent.FLAG_UPDATE_CURRENT) ?: return@forEachIndexed
      when {
        !exact -> alarms.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, ring)
        // Kiểu đồng hồ báo thức: đúng giờ cả khi máy đang ngủ sâu.
        full -> alarms.setAlarmClock(AlarmManager.AlarmClockInfo(at, tapped(context, bell)), ring)
        else -> alarms.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, ring)
      }
    }
    prefs.edit().putInt("set", list.size).apply()
  }

  private fun alarm(context: Context, n: Int, bell: JSONObject?, flag: Int): PendingIntent? {
    val intent = Intent(context, ReminderReceiver::class.java)
    bell?.let { intent.putExtra(BELL, it.toString()) }
    return PendingIntent.getBroadcast(context, n, intent, flag or PendingIntent.FLAG_IMMUTABLE)
  }

  /** Bản cũ đặt giờ bằng plugin thông báo. Những giờ đó còn sống qua lần cài đè, nên gỡ một lần cho khỏi nhắc đôi. */
  private fun forgetPlugin(context: Context, prefs: SharedPreferences) {
    if (prefs.getBoolean("moved", false)) return
    val old = TauriNotificationManager(NotificationStorage(context, ObjectMapper()), null, context, null)
    old.cancel((1..120).toList())
    prefs.edit().putBoolean("moved", true).apply()
  }

  private fun channels(context: Context, name: String, quietName: String) {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) return
    val alarm = AudioAttributes.Builder()
      .setUsage(AudioAttributes.USAGE_ALARM)
      .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
      .build()
    val channel = NotificationChannel(CHANNEL, name, NotificationManager.IMPORTANCE_HIGH).apply {
      setSound(Settings.System.DEFAULT_NOTIFICATION_URI, alarm)
      enableVibration(true)
    }
    // Kênh đã có thì chỉ tên đổi theo, phần người dùng chỉnh trong Cài đặt Android được giữ.
    // Vẫn HIGH để thẻ nổi lên và phủ được màn hình như thường.
    val quiet = NotificationChannel(QUIET, quietName, NotificationManager.IMPORTANCE_HIGH).apply {
      setSound(null, null)
      enableVibration(false)
    }
    context.getSystemService(NotificationManager::class.java).createNotificationChannels(listOf(channel, quiet))
  }

  private fun cover(context: Context, bell: JSONObject) =
    Intent(context, RemindActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK).putExtra(BELL, bell.toString())

  /** Bấm thông báo thì mở gì: thẻ phủ màn hình, hoặc app ở đúng việc đó. */
  private fun tapped(context: Context, bell: JSONObject): PendingIntent {
    val intent =
      if (bell.getBoolean("full")) cover(context, bell)
      else Widgets.open(context, bell.get("go"))
    // Hai lời nhắc phải là hai Intent khác nhau, không thì cái sau đè lên cái trước.
    intent.action = "app.blitzblitz.REMIND/${tag(bell)}"
    val flags = PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
    return PendingIntent.getActivity(context, tag(bell).hashCode(), intent, flags)
  }

  @SuppressLint("MissingPermission", "FullScreenIntentPolicy")
  fun show(context: Context, bell: JSONObject) {
    val full = bell.getBoolean("full")
    val page = tapped(context, bell)
    val silent = bell.optBoolean("silent")
    val card = NotificationCompat.Builder(context, if (silent) QUIET else CHANNEL)
      .setSmallIcon(R.drawable.ic_bell)
      .setContentTitle(bell.getString("title"))
      .setContentText(bell.getString("body"))
      .setCategory(if (full) NotificationCompat.CATEGORY_ALARM else NotificationCompat.CATEGORY_REMINDER)
      .setPriority(NotificationCompat.PRIORITY_HIGH)
      .setDefaults(if (silent) Notification.DEFAULT_LIGHTS else Notification.DEFAULT_ALL)
      .setAutoCancel(true)
      .setVisibility(if (full) NotificationCompat.VISIBILITY_PUBLIC else NotificationCompat.VISIBILITY_PRIVATE)
      .setContentIntent(page)
    val over = full && Settings.canDrawOverlays(context)
    // Đang cầm máy mà phủ được thì thẻ tự mở bên dưới. Thêm cờ toàn màn hình lúc đó chỉ làm dải thông báo nằm đè lên thẻ.
    val away = !context.getSystemService(PowerManager::class.java).isInteractive ||
      context.getSystemService(KeyguardManager::class.java).isKeyguardLocked
    if (full && (away || !over)) card.setFullScreenIntent(page, true)
    val manager = NotificationManagerCompat.from(context)
    if (manager.areNotificationsEnabled()) manager.notify(tag(bell), 0, card.build())
    if (over) {
      try {
        context.startActivity(cover(context, bell))
      } catch (e: RuntimeException) {
        Log.w(LOG, e)
      }
    }
  }

  fun clear(context: Context, bell: JSONObject) = NotificationManagerCompat.from(context).cancel(tag(bell), 0)

  /** Trang của Android còn thiếu quyền, theo thứ tự cần hỏi. */
  private fun missing(context: Context): String? = when {
    !Settings.canDrawOverlays(context) -> Settings.ACTION_MANAGE_OVERLAY_PERMISSION
    Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE &&
      !context.getSystemService(NotificationManager::class.java).canUseFullScreenIntent() ->
      Settings.ACTION_MANAGE_APP_USE_FULL_SCREEN_INTENT
    else -> null
  }

  /** Xem `phone::allow`. */
  fun allow(activity: Activity, words: JSONObject) {
    val asked = words.getBoolean("asked")
    // Người dùng tự bấm mà đã đủ quyền thì vẫn mở trang đó, để họ thấy là đang bật.
    val page = missing(activity) ?: if (asked) Settings.ACTION_MANAGE_OVERLAY_PERMISSION else return
    val open: () -> Unit = {
      try {
        activity.startActivity(Intent(page, Uri.fromParts("package", activity.packageName, null)))
      } catch (e: RuntimeException) {
        Log.w(LOG, e)
      }
    }
    if (asked) return open()
    val prefs = activity.getSharedPreferences("reminders", Context.MODE_PRIVATE)
    if (prefs.getBoolean("asked", false) || activity.isFinishing || activity.isDestroyed) return
    prefs.edit().putBoolean("asked", true).apply()
    MaterialAlertDialogBuilder(activity)
      .setTitle(words.getString("title"))
      .setMessage(words.getString("text"))
      .setPositiveButton(words.getString("yes")) { _, _ -> open() }
      .setNegativeButton(words.getString("no"), null)
      .show()
  }
}

/** Android gọi vào đây khi tới giờ, kể cả khi app đã tắt. */
class ReminderReceiver : BroadcastReceiver() {
  override fun onReceive(context: Context, intent: Intent) {
    val bell = intent.getStringExtra(Reminders.BELL) ?: return
    try {
      Reminders.show(context, JSONObject(bell))
    } catch (e: Exception) {
      Log.w("BlitzRemind", e)
    }
  }
}

/** Cửa cho Rust lúc app đang mở, xem `phone::plugin`. */
@TauriPlugin
class RingPlugin(private val activity: Activity) : Plugin(activity) {
  @Command
  fun set(invoke: Invoke) {
    try {
      Reminders.set(activity.applicationContext, invoke.getArgs())
      invoke.resolve()
    } catch (e: Exception) {
      invoke.reject(e.message)
    }
  }

  @Command
  fun allow(invoke: Invoke) {
    val words = invoke.getArgs()
    activity.runOnUiThread { Reminders.allow(activity, words) }
    invoke.resolve()
  }
}
