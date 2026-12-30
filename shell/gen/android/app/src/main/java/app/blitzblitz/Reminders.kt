package app.blitzblitz

import android.annotation.SuppressLint
import android.app.Activity
import android.app.AlarmManager
import android.app.AppOpsManager
import android.app.KeyguardManager
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.usage.UsageEvents
import android.app.usage.UsageStatsManager
import android.content.ActivityNotFoundException
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.SharedPreferences
import android.content.pm.PackageManager
import android.media.AudioAttributes
import android.media.AudioManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.PowerManager
import android.os.Process
import android.provider.Settings
import android.util.Log
import androidx.activity.result.ActivityResult
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.TauriPlugin
import app.tauri.notification.NotificationStorage
import app.tauri.notification.TauriNotificationManager
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import app.tauri.plugin.PluginManager
import com.fasterxml.jackson.databind.ObjectMapper
import com.google.android.material.dialog.MaterialAlertDialogBuilder
import java.io.File
import org.json.JSONObject

/**
 * Đặt giờ các lời nhắc và hiện khi tới giờ. Nhắc gì, lúc nào, thông báo ghi gì và có nút nào là do Rust tính (`phone.rs`,
 * `widget/card.rs`).
 *
 * Tới giờ thì luôn có thông báo, trả lời được bằng nút ngay trên đó. Tấm nhắc (`RemindActivity`) chỉ đè lên khi không chen
 * vào việc đang làm: máy đang khóa hay tắt màn hình, hoặc đang ở màn hình chính. Đang ở app khác, kể cả game, thì chỉ có
 * thông báo.
 *
 * Máy khóa thì tấm đi theo thông báo toàn màn hình. Muốn tự mở ở màn hình chính thì cần hai quyền: "Hiển thị trên ứng dụng
 * khác" để mở được, và "Truy cập dữ liệu sử dụng" để biết đang ở màn hình chính. Thiếu một trong hai thì chỉ có thông báo.
 * Tiếng và rung luôn đi theo thông báo, nên theo đúng chế độ chuông của máy.
 */
object Reminders {
  /** Một lời nhắc dạng JSON, đi kèm Intent. */
  const val BELL = "app.blitzblitz.BELL"
  /** Tên gốc của các kênh. Kênh mang đúng tên này là của bản 0.2, kêu như báo thức, giờ bỏ. */
  private const val CHANNEL = "reminder"
  /** Lời nhắc trong giờ im lặng: không kêu, không rung. */
  private const val QUIET = "reminder_quiet"
  /** Các tiếng nhắc người dùng chọn được, `Bell` bên Rust. */
  private val TUNES = listOf("soft", "wood", "cheer", "silent")
  private const val LOG = "BlitzRemind"

  /** Cùng một việc ở cùng một giờ là cùng một lời nhắc. */
  fun tag(bell: JSONObject) = "${bell.getString("id")}@${bell.getLong("at")}"

  /**
   * Thay trọn danh sách đã đặt lần trước bằng `bells`, trừ những giờ vừa tới mà Android chưa kịp kêu. Máy khác hiện thẻ nhanh
   * hơn một chút là danh sách được giao lại ngay lúc đó, và gỡ chúng đi là lỡ lời nhắc. Kêu thừa thì không sao: lúc kêu
   * [ring] vẫn hỏi Rust lời nhắc đó còn đáng nhắc không.
   */
  @Synchronized
  fun set(context: Context, bells: JSONObject) {
    val prefs = context.getSharedPreferences("reminders", Context.MODE_PRIVATE)
    forgetPlugin(context, prefs)
    val alarms = context.getSystemService(AlarmManager::class.java)
    val now = System.currentTimeMillis()
    val drop = { old: PendingIntent ->
      alarms.cancel(old)
      old.cancel()
    }
    // Bản cũ đánh số các giờ đã đặt. Chúng còn sống qua lần cài đè, nên gỡ một lần cho khỏi nhắc đôi.
    val numbered = Intent(context, ReminderReceiver::class.java)
    for (n in 0 until prefs.getInt("set", 0)) {
      PendingIntent.getBroadcast(context, n, numbered, PendingIntent.FLAG_NO_CREATE or PendingIntent.FLAG_IMMUTABLE)?.let(drop)
    }
    for (tag in prefs.getStringSet("tags", null).orEmpty()) {
      if (tag.substringAfterLast('@').toLong() > now) alarm(context, tag, null, PendingIntent.FLAG_NO_CREATE)?.let(drop)
    }
    val tune = bells.getString("tune")
    dropChannels(context, tune)
    val full = bells.getBoolean("full")
    val exact = Build.VERSION.SDK_INT < Build.VERSION_CODES.S || alarms.canScheduleExactAlarms()
    val list = bells.getJSONArray("set").objects()
    list.forEach { bell ->
      val at = bell.getLong("at")
      // Giờ đã qua thì Android kêu ngay, thành nhắc hai lần.
      if (at <= now) return@forEach
      // Lúc kêu app có thể đã tắt, nên mọi thứ cần để hiện đi theo từng lời nhắc.
      bell.put("full", full).put("tune", tune)
        .put("channel", bells.getString("channel")).put("quiet", bells.getString("quiet"))
      val ring = alarm(context, tag(bell), bell, PendingIntent.FLAG_UPDATE_CURRENT) ?: return@forEach
      when {
        !exact -> alarms.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, ring)
        // Kiểu đồng hồ báo thức: đúng giờ cả khi máy đang ngủ sâu.
        full -> alarms.setAlarmClock(AlarmManager.AlarmClockInfo(at, tapped(context, bell)), ring)
        else -> alarms.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, ring)
      }
    }
    prefs.edit().remove("set").putStringSet("tags", list.map { tag(it) }.toSet()).apply()
  }

  /** Mỗi lời nhắc một action riêng, nên đặt lại cùng một lời nhắc là thay đúng giờ hẹn cũ của nó. */
  private fun alarm(context: Context, tag: String, bell: JSONObject?, flag: Int): PendingIntent? {
    val intent = Intent(context, ReminderReceiver::class.java).setAction("app.blitzblitz.RING/$tag")
    bell?.let { intent.putExtra(BELL, it.toString()) }
    return PendingIntent.getBroadcast(context, 0, intent, flag or PendingIntent.FLAG_IMMUTABLE)
  }

  /** Bản cũ đặt giờ bằng plugin thông báo. Những giờ đó còn sống qua lần cài đè, nên gỡ một lần cho khỏi nhắc đôi. */
  private fun forgetPlugin(context: Context, prefs: SharedPreferences) {
    if (prefs.getBoolean("moved", false)) return
    val old = TauriNotificationManager(NotificationStorage(context, ObjectMapper()), null, context, null)
    old.cancel((1..120).toList())
    prefs.edit().putBoolean("moved", true).apply()
  }

  /** Bỏ kênh cũ và kênh của tiếng không còn chọn, để Cài đặt của Android chỉ còn một "Nhắc giờ". */
  private fun dropChannels(context: Context, tune: String) {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) return
    val manager = context.getSystemService(NotificationManager::class.java)
    for (id in listOf(CHANNEL) + TUNES.map { "${CHANNEL}_$it" }) {
      if (id != "${CHANNEL}_$tune") manager.deleteNotificationChannel(id)
    }
  }

  /** Kênh của một lời nhắc, chưa có thì tạo. Android không cho đổi tiếng và rung của kênh đã tạo, nên mỗi tiếng một kênh. */
  private fun channel(context: Context, bell: JSONObject): String {
    val silent = bell.optBoolean("silent")
    val tune = bell.optString("tune", "soft")
    val id = if (silent) QUIET else "${CHANNEL}_$tune"
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
      val label = bell.optString(if (silent) "quiet" else "channel", "BlitzBlitz")
      // Vẫn HIGH cả khi im, để thông báo nổi lên và mở được tấm nhắc như thường.
      val channel = NotificationChannel(id, label, NotificationManager.IMPORTANCE_HIGH)
      val use = AudioAttributes.Builder()
        .setUsage(AudioAttributes.USAGE_NOTIFICATION)
        .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
        .build()
      channel.setSound(if (silent) null else sound(context, tune), use)
      channel.enableVibration(!silent)
      context.getSystemService(NotificationManager::class.java).createNotificationChannel(channel)
    }
    return id
  }

  /** Tiếng nhắc như trên máy tính, file do `scripts/bells.mjs` tạo. Chọn "Im lặng" thì chỉ rung. */
  private fun sound(context: Context, tune: String): Uri? {
    val file = when (tune) {
      "silent" -> return null
      "wood" -> R.raw.bell_wood
      "cheer" -> R.raw.bell_cheer
      else -> R.raw.bell_soft
    }
    // Địa chỉ theo tên, không theo số: số đổi sau mỗi bản cài, mà kênh giữ địa chỉ này mãi.
    return Uri.parse("android.resource://${context.packageName}/raw/${context.resources.getResourceEntryName(file)}")
  }

  private fun cover(context: Context, bell: JSONObject) =
    Intent(context, RemindActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK).putExtra(BELL, bell.toString())

  /** Bấm thông báo thì mở gì: tấm nhắc, hoặc app ở đúng việc đó. */
  private fun tapped(context: Context, bell: JSONObject): PendingIntent {
    val intent =
      if (bell.getBoolean("full")) cover(context, bell)
      else Widgets.open(context, bell.get("go"))
    // Hai lời nhắc phải là hai Intent khác nhau, không thì cái sau đè lên cái trước.
    intent.action = "app.blitzblitz.REMIND/${tag(bell)}"
    val flags = PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
    return PendingIntent.getActivity(context, tag(bell).hashCode(), intent, flags)
  }

  /** Ba thứ Rust cần để biết đang nói tới lời nhắc nào. */
  fun which(bell: JSONObject): JSONObject =
    JSONObject().put("what", bell.getString("what")).put("id", bell.getString("id")).put("at", bell.getLong("at"))

  /**
   * Các lời nhắc đang hiện, ở khay thông báo hay trên tấm nhắc. Phải hỏi cả hai nơi: bấm vào thông báo để mở tấm thì
   * Android gỡ luôn thông báo đó.
   */
  fun posted(context: Context): List<JSONObject> {
    val tray = context.getSystemService(NotificationManager::class.java).activeNotifications
      .mapNotNull { it.notification.extras.getString(BELL) }
      .map { JSONObject(it) }
    return (tray + RemindActivity.waiting()).distinctBy { tag(it) }
  }

  /**
   * Tới giờ. Hỏi Rust trước, và Rust đợi một chút để nhận nốt những gì máy khác vừa làm: việc đã xong ở máy tính thì điện
   * thoại không kêu nữa. Lâu quá mà chưa có câu trả lời thì cứ đăng bằng chữ đã giao từ trước, vì lỡ một lời nhắc là lỗi
   * nặng nhất.
   */
  fun ring(receiver: BroadcastReceiver, context: Context, bell: JSONObject) {
    val pending = receiver.goAsync()
    val away = !context.getSystemService(PowerManager::class.java).isInteractive ||
      context.getSystemService(KeyguardManager::class.java).isKeyguardLocked
    val main = Handler(Looper.getMainLooper())
    var rung = false
    fun show(note: JSONObject?) {
      post(context, bell, note, away)
      if (rung) return
      rung = true
      if (bell.getBoolean("full") && Settings.canDrawOverlays(context) && (away || RemindActivity.showing || atHome(context))) {
        try {
          context.startActivity(cover(context, bell))
          RemindActivity.called()
        } catch (e: RuntimeException) {
          Log.w(LOG, e)
        }
      }
    }
    val late = Runnable { show(null) }
    main.postDelayed(late, 5_000)
    Widgets.ask(context, JSONObject().put("note", which(bell)).put("fresh", 4_000)) { reply ->
      // Mọi thứ về hiện hay gỡ đều ở luồng chính, nên không đua với `late`.
      main.post {
        try {
          main.removeCallbacks(late)
          val note = reply?.optJSONObject("note")
          when {
            note != null -> show(note)
            reply != null -> clear(context, bell)
            !rung -> show(null)
          }
        } finally {
          pending.finish()
        }
      }
    }
  }

  /**
   * Một nút trên thông báo, hoặc vuốt bỏ thông báo: làm như bấm đúng nút đó trên tấm nhắc. Không ghi được thì thông báo
   * hiện lại. Máy khác vừa trả lời lời nhắc này rồi thì Rust không làm gì thêm.
   */
  fun answer(receiver: BroadcastReceiver, context: Context, bell: JSONObject) {
    val ask = JSONObject().put("card", which(bell).put("tap", bell.get("tap"))).put("fresh", 3_000)
    // Gỡ ngay, để thấy đã bấm được và không bấm hai lần.
    clear(context, bell)
    RemindActivity.answered(bell)
    val pending = receiver.goAsync()
    Widgets.ask(context, ask) { reply ->
      try {
        if (reply == null) post(context, bell, null, false)
      } finally {
        pending.finish()
      }
    }
  }

  private fun button(context: Context, bell: JSONObject, n: Int, tap: Any): PendingIntent {
    val intent = Intent(context, ReminderReceiver::class.java)
      // Mỗi nút một action riêng, không thì Android coi là một và nút sau đè nút trước.
      .setAction("app.blitzblitz.ANSWER/$n/${tag(bell)}")
      .putExtra(BELL, JSONObject(bell.toString()).put("tap", tap).toString())
    return PendingIntent.getBroadcast(context, 0, intent, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
  }

  /**
   * Thứ đang ở trước mặt có phải màn hình chính không. Android chỉ kể khi người dùng đã bật "Truy cập dữ liệu sử dụng" cho
   * app; chưa bật thì danh sách trống, coi như đang ở app khác.
   */
  @SuppressLint("InlinedApi")
  private fun atHome(context: Context): Boolean {
    val ask = Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_HOME)
    val home = context.packageManager.resolveActivity(ask, PackageManager.MATCH_DEFAULT_ONLY)?.activityInfo?.packageName
    val now = System.currentTimeMillis()
    val events = context.getSystemService(UsageStatsManager::class.java).queryEvents(now - AlarmManager.INTERVAL_DAY, now)
      ?: return false
    val event = UsageEvents.Event()
    var front: String? = null
    while (events.getNextEvent(event)) {
      if (event.eventType == UsageEvents.Event.ACTIVITY_RESUMED) front = event.packageName
    }
    return front != null && front == home
  }

  /** Đăng thông báo, hoặc thay chữ của thông báo đang có. `note` trống là chưa hỏi được Rust. */
  @SuppressLint("MissingPermission", "FullScreenIntentPolicy")
  private fun post(context: Context, bell: JSONObject, note: JSONObject?, away: Boolean) {
    val full = bell.getBoolean("full")
    val page = tapped(context, bell)
    val silent = bell.optBoolean("silent")
    val card = NotificationCompat.Builder(context, channel(context, bell))
      .setSmallIcon(R.drawable.ic_bell)
      .setContentTitle(note?.getString("title") ?: bell.getString("title"))
      .setContentText(note?.getString("line") ?: bell.getString("body"))
      // Lần thay chữ không được kêu thêm lần nữa.
      .setOnlyAlertOnce(true)
      .setCategory(NotificationCompat.CATEGORY_REMINDER)
      .setPriority(NotificationCompat.PRIORITY_HIGH)
      // Từ Android 8 tiếng và rung là của kênh; hai dòng này cho Android 7.
      .setDefaults(if (silent) Notification.DEFAULT_LIGHTS else Notification.DEFAULT_LIGHTS or Notification.DEFAULT_VIBRATE)
      .setSound(if (silent) null else sound(context, bell.optString("tune", "soft")), AudioManager.STREAM_NOTIFICATION)
      .setAutoCancel(true)
      .setVisibility(if (full) NotificationCompat.VISIBILITY_PUBLIC else NotificationCompat.VISIBILITY_PRIVATE)
      .setContentIntent(page)
      // Vuốt bỏ ở đây là đóng lời nhắc trên mọi máy, như bấm Đóng ở thẻ trên máy tính.
      .setDeleteIntent(button(context, bell, -1, "close"))
      .addExtras(Bundle().apply { putString(BELL, bell.toString()) })
    if (note != null) {
      card.setStyle(NotificationCompat.BigTextStyle().bigText(note.getString("long")))
      note.getJSONArray("acts").objects().forEachIndexed { n, act ->
        card.addAction(0, act.getString("say"), button(context, bell, n, act.get("tap")))
      }
    }
    if (full && away) card.setFullScreenIntent(page, true)
    val manager = NotificationManagerCompat.from(context)
    if (manager.areNotificationsEnabled()) manager.notify(tag(bell), 0, card.build())
  }

  fun clear(context: Context, bell: JSONObject) = NotificationManagerCompat.from(context).cancel(tag(bell), 0)

  /** Trang của Android còn thiếu quyền, theo thứ tự cần hỏi. */
  private fun missing(context: Context): String? = when {
    !Settings.canDrawOverlays(context) -> Settings.ACTION_MANAGE_OVERLAY_PERMISSION
    Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE &&
      !context.getSystemService(NotificationManager::class.java).canUseFullScreenIntent() ->
      Settings.ACTION_MANAGE_APP_USE_FULL_SCREEN_INTENT
    !seesApps(context) -> Settings.ACTION_USAGE_ACCESS_SETTINGS
    else -> null
  }

  /** Người dùng đã bật "Truy cập dữ liệu sử dụng" chưa, xem [atHome]. */
  @Suppress("DEPRECATION")
  private fun seesApps(context: Context) = context.getSystemService(AppOpsManager::class.java)
    .checkOpNoThrow(AppOpsManager.OPSTR_GET_USAGE_STATS, Process.myUid(), context.packageName) == AppOpsManager.MODE_ALLOWED

  /** Xin cho app chạy không giới hạn pin: máy nằm yên lâu thì Android cắt mạng của mọi app không có quyền này. */
  @SuppressLint("BatteryLife")
  fun power(activity: Activity) {
    val free = activity.getSystemService(PowerManager::class.java).isIgnoringBatteryOptimizations(activity.packageName)
    val ask = Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS, Uri.fromParts("package", activity.packageName, null))
    val list = Intent(Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS)
    // Đã có quyền thì mở danh sách, để người dùng thấy là đang bật.
    for (page in if (free) listOf(list) else listOf(ask, list)) {
      try {
        return activity.startActivity(page)
      } catch (e: RuntimeException) {
        Log.w(LOG, e)
      }
    }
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
        // Vài máy không mở được trang quyền của riêng một app, phải mở cả danh sách.
        try {
          activity.startActivity(Intent(page))
        } catch (again: RuntimeException) {
          Log.w(LOG, again)
        }
      }
    }
    if (asked) return open()
    val prefs = activity.getSharedPreferences("reminders", Context.MODE_PRIVATE)
    // Khóa mới từ khi cần thêm quyền xem đang mở app nào, để người đã trả lời lần trước được hỏi lại một lần.
    if (prefs.getBoolean("asked.home", false) || activity.isFinishing || activity.isDestroyed) return
    prefs.edit().putBoolean("asked.home", true).apply()
    MaterialAlertDialogBuilder(activity)
      .setTitle(words.getString("title"))
      .setMessage(words.getString("text"))
      .setPositiveButton(words.getString("yes")) { _, _ -> open() }
      .setNegativeButton(words.getString("no"), null)
      .show()
  }
}

/** Android gọi vào đây khi tới giờ và khi bấm nút trên thông báo, kể cả khi app đã tắt. */
class ReminderReceiver : BroadcastReceiver() {
  override fun onReceive(context: Context, intent: Intent) {
    try {
      val bell = JSONObject(intent.getStringExtra(Reminders.BELL) ?: return)
      if (bell.has("tap")) Reminders.answer(this, context, bell) else Reminders.ring(this, context, bell)
    } catch (e: Exception) {
      Log.w("BlitzRemind", e)
    }
  }
}

/** Cửa cho Rust lúc app đang mở, xem `phone::plugin`. */
@TauriPlugin
class RingPlugin(private val activity: Activity) : Plugin(activity) {
  /** Màn đang mở. `activity` là màn đầu tiên của tiến trình, và Android có thể đã hủy nó rồi mở màn khác. */
  private val screen: Activity get() = PluginManager.activity ?: activity

  /**
   * Tauri gọi mọi lệnh ở luồng giao diện, mà luồng đó cũng nhận từng điểm của bút. Đặt lại cả trăm giờ hẹn ở đó thì nét đang
   * vẽ bị khựng, nên việc này làm ở luồng của [Widgets].
   */
  @Command
  fun set(invoke: Invoke) = Widgets.aside {
    try {
      Reminders.set(activity.applicationContext, invoke.getArgs())
      // Dữ liệu vừa đổi, có thể từ máy khác: thông báo của việc đã xong phải đi, và widget phải theo kịp.
      Widgets.refresh(activity)
      invoke.resolve()
    } catch (e: Exception) {
      invoke.reject(e.message)
    }
  }

  @Command
  fun allow(invoke: Invoke) {
    val words = invoke.getArgs()
    screen.runOnUiThread { Reminders.allow(screen, words) }
    invoke.resolve()
  }

  /** Mở một link bằng trình duyệt, app thư hay app gọi điện của máy. */
  @Command
  fun openWeb(invoke: Invoke) {
    val go = Intent(Intent.ACTION_VIEW, Uri.parse(invoke.getArgs().getString("address"))).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
    screen.runOnUiThread {
      try {
        screen.startActivity(go)
        invoke.resolve()
      } catch (e: ActivityNotFoundException) {
        invoke.reject(e.message)
      }
    }
  }

  @Command
  fun power(invoke: Invoke) {
    screen.runOnUiThread { Reminders.power(screen) }
    invoke.resolve()
  }

  /** Icon người dùng vừa chọn, xem [Icons]. */
  @Command
  fun icon(invoke: Invoke) {
    Icons.want(activity, invoke.getArgs().getString("code"))
    invoke.resolve()
  }

  /** Hai lệnh của `update.rs`, xem [Updates]. */
  @Command
  fun metered(invoke: Invoke) = invoke.resolve(JSObject().put("metered", Updates.metered(activity)))

  @Command
  fun install(invoke: Invoke) {
    Updates.begin(invoke)
    if (Updates.allowed(activity)) return Updates.install(activity)
    screen.runOnUiThread {
      try {
        startActivityForResult(invoke, Updates.permission(activity), "installAllowed")
      } catch (e: RuntimeException) {
        Updates.end("failed", e.message)
      }
    }
  }

  /** Người dùng vừa quay lại từ trang quyền. */
  @ActivityCallback
  @Suppress("UNUSED_PARAMETER")
  fun installAllowed(invoke: Invoke, result: ActivityResult) {
    if (Updates.allowed(activity)) Updates.install(activity) else Updates.end("denied")
  }

  /** Lưu ảnh ở `path` vào thư viện ảnh, xem [Pictures]. `able` là máy này có lưu được không. */
  @Command
  fun picture(invoke: Invoke) = Widgets.aside {
    try {
      val args = invoke.getArgs()
      if (Pictures.able) Pictures.save(activity.applicationContext, File(args.getString("path")), args.getString("name"))
      invoke.resolve(JSObject().put("able", Pictures.able))
    } catch (e: Exception) {
      invoke.reject(e.message)
    }
  }

  /** Hai lệnh của `vault.rs`, xem [Vault]. */
  @Command
  fun secretGet(invoke: Invoke) {
    try {
      invoke.resolve(JSObject().put("secret", Vault.get(activity, invoke.getArgs().getString("name"))))
    } catch (e: Exception) {
      invoke.reject(e.message)
    }
  }

  @Command
  fun secretSet(invoke: Invoke) {
    try {
      val args = invoke.getArgs()
      Vault.set(activity, args.getString("name"), args.getString("secret"))
      invoke.resolve()
    } catch (e: Exception) {
      invoke.reject(e.message)
    }
  }
}
