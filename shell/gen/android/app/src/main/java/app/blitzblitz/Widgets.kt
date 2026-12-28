package app.blitzblitz

import android.app.AlarmManager
import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.BroadcastReceiver
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import android.util.Log
import android.util.SizeF
import android.widget.RemoteViews
import androidx.core.app.NotificationManagerCompat
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicBoolean
import kotlin.math.min
import kotlin.math.roundToInt
import kotlin.math.sqrt
import org.json.JSONArray
import org.json.JSONObject
import org.json.JSONTokener

/** Phần Rust, ở `shell/src/widget/bridge.rs`. */
object Core {
  init {
    System.loadLibrary("blitz_shell")
  }

  external fun ask(dir: String, ask: String): String?

  /** Một màn mới vừa được dựng, trang của nó chưa nạp: các lần [go] sau đây đợi tới khi trang nghe được. */
  external fun renew()

  /** Mở app ở đúng chỗ này. */
  external fun go(to: String)

  /** Năm hàm sau là của `Keep.kt`. Đợi được dữ liệu mới gọi xong, nên không gọi từ luồng giao diện, trừ [stir]. */
  external fun keep(dir: String): Boolean

  external fun await(seen: Long): Long

  external fun stir()

  external fun rest()

  external fun retry()
}

/** Android nhận ra widget theo tên lớp, nên mỗi widget có một lớp riêng. Đổi tên lớp thì widget người dùng đã đặt sẽ mất. */
abstract class Widget : AppWidgetProvider() {
  override fun onReceive(context: Context, intent: Intent) {
    when (intent.action) {
      Widgets.TAP -> {
        val tap = JSONTokener(intent.getStringExtra(Widgets.TAP) ?: return).nextValue()
        val id = intent.getIntExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, AppWidgetManager.INVALID_APPWIDGET_ID)
        Widgets.work(context, JSONObject().put("tap", JSONArray().put(id).put(tap)), goAsync())
      }
      AppWidgetManager.ACTION_APPWIDGET_UPDATE,
      AppWidgetManager.ACTION_APPWIDGET_OPTIONS_CHANGED,
      Widgets.REDRAW,
      Intent.ACTION_BOOT_COMPLETED,
      Intent.ACTION_MY_PACKAGE_REPLACED,
      Intent.ACTION_TIME_CHANGED,
      Intent.ACTION_TIMEZONE_CHANGED -> Widgets.refresh(context, goAsync())
      else -> super.onReceive(context, intent)
    }
  }

  override fun onDeleted(context: Context, ids: IntArray) =
    Widgets.work(context, JSONObject().put("gone", JSONArray(ids.toList())), goAsync())
}

class ZetWidget : Widget()
class AddWidget : Widget()
class NextWidget : Widget()
class LotWidget : Widget()
class WeekWidget : Widget()
class MatrixWidget : Widget()
class HabitWidget : Widget()
class BubblesWidget : Widget()
class ProfileWidget : Widget()
class BoardWidget : Widget()
class PhotoWidget : Widget()
class CountWidget : Widget()
class PetWidget : Widget()
class FlashWidget : Widget()

/**
 * Rust quyết định vẽ gì và bấm vào đâu thì làm gì. Ở đây chỉ hỏi Rust, đưa hình lên màn hình chính, và nhờ Android gọi lại
 * khi hình sắp cũ.
 */
object Widgets {
  const val TAP = "app.blitzblitz.TAP"
  const val REDRAW = "app.blitzblitz.REDRAW"
  const val GO = "app.blitzblitz.GO"
  private const val LOG = "BlitzWidget"

  /** Tên bên trái là `Kind` trong `shell/src/widget/mod.rs`. */
  private val KINDS = mapOf(
    "zet" to ZetWidget::class.java,
    "add" to AddWidget::class.java,
    "next" to NextWidget::class.java,
    "lot" to LotWidget::class.java,
    "week" to WeekWidget::class.java,
    "matrix" to MatrixWidget::class.java,
    "habit" to HabitWidget::class.java,
    "bubbles" to BubblesWidget::class.java,
    "profile" to ProfileWidget::class.java,
    "board" to BoardWidget::class.java,
    "photo" to PhotoWidget::class.java,
    "count" to CountWidget::class.java,
    "pet" to PetWidget::class.java,
    "flash" to FlashWidget::class.java,
  )

  private class Slot(val id: Int, val kind: String, val sizes: List<SizeF>)

  /** Mọi việc chạy lần lượt ở một luồng, nên bấm liền mấy cái thì vẫn đúng thứ tự. */
  private val worker = Executors.newSingleThreadExecutor()
  private val waiting = AtomicBoolean()

  /** Vẽ lại mọi widget và gỡ những thông báo đã cũ. Gọi dồn dập thì chỉ làm một lần. */
  fun refresh(context: Context, pending: BroadcastReceiver.PendingResult? = null) {
    if (waiting.getAndSet(true)) {
      pending?.finish()
      return
    }
    run(pending) {
      waiting.set(false)
      serve(context.applicationContext, JSONObject())
    }
  }

  /** Làm một việc, rồi vẽ lại mọi widget vì việc đó có thể đổi cả những widget khác. */
  fun work(context: Context, ask: JSONObject, pending: BroadcastReceiver.PendingResult? = null) =
    run(pending) { serve(context.applicationContext, ask) }

  /** Như [work], nhưng đưa lại câu trả lời của Rust, `null` là hỏi không được. */
  fun ask(context: Context, ask: JSONObject, then: (JSONObject?) -> Unit) = run(null) {
    val reply = try {
      serve(context.applicationContext, ask)
    } catch (e: Exception) {
      Log.w(LOG, e)
      null
    }
    then(reply)
  }

  /** Làm một việc khác ở luồng của widget, để luồng giao diện được rảnh. */
  fun aside(job: () -> Unit) = run(null, job)

  /** Các habit để chọn: id và tên. */
  fun habits(context: Context, then: (List<Pair<String, String>>) -> Unit) = ask(context, JSONObject().put("habits", true)) { reply ->
    val all = reply?.getJSONArray("habits") ?: JSONArray()
    then(all.arrays().map { it.getString(0) to it.getString(1) })
  }

  private fun run(pending: BroadcastReceiver.PendingResult?, job: () -> Unit) = worker.execute {
    try {
      job()
    } catch (e: Exception) {
      Log.w(LOG, e)
    } finally {
      pending?.finish()
    }
  }

  private fun serve(context: Context, ask: JSONObject): JSONObject? {
    val manager = AppWidgetManager.getInstance(context)
    val slots = KINDS.flatMap { (kind, type) ->
      manager.getAppWidgetIds(ComponentName(context, type)).map { Slot(it, kind, sizes(context, manager, it)) }
    }
    // Android quên mọi giờ hẹn sau khi khởi động lại, nên khi đó Rust phải giao lại lời nhắc dù không có gì đổi.
    val prefs = context.getSharedPreferences("widget", Context.MODE_PRIVATE)
    val boot = Settings.Global.getInt(context.contentResolver, Settings.Global.BOOT_COUNT, 0)
    val lost = prefs.getInt("boot", -1) != boot

    val metrics = context.resources.displayMetrics
    val corner =
      if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) 0f
      else context.resources.getDimension(android.R.dimen.system_app_widget_background_radius) / metrics.density
    val draw = slots.map { slot ->
      val sizes = slot.sizes.map { JSONArray().put(it.width.toDouble()).put(it.height.toDouble()) }
      JSONObject().put("id", slot.id).put("kind", slot.kind).put("sizes", JSONArray(sizes)).put("corner", corner.toDouble())
    }
    val posted = Reminders.posted(context)
    ask.put("draw", JSONArray(draw)).put("lost", lost).put("posted", JSONArray(posted.map { Reminders.which(it) }))
    ask.put("allowed", NotificationManagerCompat.from(context).areNotificationsEnabled())
    val reply = JSONObject(Core.ask(context.dataDir.absolutePath, ask.toString()) ?: return null)
    if (reply.has("error")) {
      Log.w(LOG, reply.getString("error"))
      return null
    }

    reply.optJSONObject("bells")?.let { Reminders.set(context, it) }
    val over = reply.getJSONArray("over").objects().map { Reminders.tag(it) }
    posted.filter { Reminders.tag(it) in over }.forEach {
      Reminders.clear(context, it)
      RemindActivity.answered(it)
    }
    Keep.set(context, reply.getBoolean("keep"))
    if (lost) prefs.edit().putInt("boot", boot).apply()
    val themes = when (reply.getString("theme")) {
      "light" -> listOf(0)
      "dark" -> listOf(1)
      else -> listOf(0, 1)
    }
    reply.getJSONArray("drawn").objects().zip(slots).forEach { (drawn, slot) ->
      // Một widget vẽ hỏng thì những widget khác vẫn phải được vẽ.
      try {
        manager.updateAppWidget(slot.id, views(context, slot, drawn.getJSONArray("faces").objects(), themes))
      } catch (e: Exception) {
        Log.w(LOG, slot.kind, e)
      }
    }
    if (slots.isNotEmpty() && !reply.isNull("next")) later(context, reply.getLong("next"))
    return reply
  }

  /** Cỡ của widget lúc máy đứng, rồi lúc máy nằm, tính bằng dp. */
  private fun sizes(context: Context, manager: AppWidgetManager, id: Int): List<SizeF> {
    val options: Bundle = manager.getAppWidgetOptions(id)
    fun size(w: String, h: String) = SizeF(options.getInt(w).toFloat(), options.getInt(h).toFloat())
    val tall = size(AppWidgetManager.OPTION_APPWIDGET_MIN_WIDTH, AppWidgetManager.OPTION_APPWIDGET_MAX_HEIGHT)
    val wide = size(AppWidgetManager.OPTION_APPWIDGET_MAX_WIDTH, AppWidgetManager.OPTION_APPWIDGET_MIN_HEIGHT)
    val known = listOf(tall, wide).filter { it.width > 0 && it.height > 0 }.distinct()
    if (known.isNotEmpty()) return known
    // Có launcher không báo cỡ. Khi đó lấy cỡ nhỏ nhất mà widget xin.
    val info = manager.getAppWidgetInfo(id) ?: return listOf(SizeF(160f, 160f))
    val density = context.resources.displayMetrics.density
    return listOf(SizeF(info.minWidth / density, info.minHeight / density))
  }

  private fun views(context: Context, slot: Slot, faces: List<JSONObject>, themes: List<Int>): RemoteViews {
    val metrics = context.resources.displayMetrics
    // Android bỏ widget nào mang ảnh lớn hơn 1,5 lần màn hình. Sắp tới mức đó thì vẽ thưa điểm hơn.
    val want = slot.sizes.map { it.width * it.height }.sum() * metrics.density * metrics.density * themes.size
    val fine = min(1f, sqrt(1.2f * metrics.widthPixels * metrics.heightPixels / want))
    val all = slot.sizes.zip(faces).mapIndexed { turn, (size, face) ->
      val (w, h) = listOf(size.width, size.height).map { it * metrics.density }
      val drawn = themes.map { Painter(context, it).draw(face, (w * fine).roundToInt(), (h * fine).roundToInt()) }
      RemoteViews(context.packageName, R.layout.widget).apply {
        // Launcher tự chọn ảnh sáng hay tối theo máy, nên đổi chế độ là đổi ngay, không phải đợi app vẽ lại.
        setImageViewBitmap(R.id.light, drawn.first())
        setImageViewBitmap(R.id.dark, drawn.last())
        setContentDescription(android.R.id.background, face.getString("say"))
        removeAllViews(R.id.taps)
        val scale = w / face.getDouble("w").toFloat()
        face.getJSONArray("taps").objects().forEachIndexed { n, spot ->
          val (left, top, wide, tall) = spot.getJSONArray("at").floats().map { it * scale }
          val area = RemoteViews(context.packageName, R.layout.widget_tap)
          area.setContentDescription(R.id.tap, spot.getString("say"))
          val edges = listOf(left, top, w - left - wide, h - top - tall).map { it.roundToInt().coerceAtLeast(0) }
          area.setViewPadding(R.id.pad, edges[0], edges[1], edges[2], edges[3])
          area.setOnClickPendingIntent(R.id.tap, press(context, slot, turn * 100 + n, spot.get("tap")))
          addView(R.id.taps, area)
        }
      }
    }
    return if (all.size == 2) RemoteViews(all[1], all[0]) else all[0]
  }

  /** Mở app thì đi thẳng vào Activity, vì Android không cho mở app từ một broadcast. Còn lại thì về [Widget.onReceive]. */
  private fun press(context: Context, slot: Slot, n: Int, tap: Any): PendingIntent {
    val code = slot.id * 200 + n
    val flags = PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
    if (tap is JSONObject && tap.has("open")) return PendingIntent.getActivity(context, code, open(context, tap.opt("open")), flags)
    val hit = Intent(context, KINDS.getValue(slot.kind)).setAction(TAP)
      .putExtra(TAP, json(tap))
      .putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, slot.id)
    return PendingIntent.getBroadcast(context, code, hit, flags)
  }

  /** Mở app, ở đúng chỗ `to` nếu có. */
  fun open(context: Context, to: Any?): Intent {
    val app = Intent(context, AppActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
    if (to != null && to != JSONObject.NULL) app.putExtra(GO, json(to))
    return app
  }

  private fun json(value: Any) = if (value is String) JSONObject.quote(value) else value.toString()

  /** Hẹn lần vẽ kế tiếp. Không đánh thức máy: màn hình đang tắt thì không ai nhìn. */
  private fun later(context: Context, at: Long) {
    val alarms = context.getSystemService(AlarmManager::class.java)
    val redraw = Intent(context, ZetWidget::class.java).setAction(REDRAW)
    val then = PendingIntent.getBroadcast(context, 0, redraw, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S || alarms.canScheduleExactAlarms()) {
      alarms.setExact(AlarmManager.RTC, at, then)
    } else {
      alarms.set(AlarmManager.RTC, at, then)
    }
  }
}

fun JSONArray.objects(): List<JSONObject> = (0 until length()).map { getJSONObject(it) }

fun JSONArray.arrays(): List<JSONArray> = (0 until length()).map { getJSONArray(it) }

fun JSONArray.floats(): List<Float> = (0 until length()).map { getDouble(it).toFloat() }
