package app.blitzblitz

import android.app.KeyguardManager
import android.content.Intent
import android.content.res.Configuration
import android.os.Build
import android.os.Bundle
import android.view.View
import android.view.WindowManager
import android.widget.FrameLayout
import android.widget.ImageView
import androidx.activity.enableEdgeToEdge
import androidx.appcompat.app.AppCompatActivity
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import kotlin.math.roundToInt
import org.json.JSONObject

/**
 * Thẻ nhắc phủ cả màn hình, hiện cả trên màn hình khóa. Hình và chỗ bấm do Rust tính (`widget/card.rs`), vẽ bằng
 * `Painter` như widget. Nhiều lời nhắc tới cùng lúc thì xếp hàng, cái tới trước lên trước.
 */
class RemindActivity : AppCompatActivity() {
  private val waiting = mutableListOf<JSONObject>()
  private var picking = false
  private lateinit var picture: ImageView
  private lateinit var taps: FrameLayout

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O_MR1) {
      setShowWhenLocked(true)
      setTurnScreenOn(true)
    } else {
      @Suppress("DEPRECATION")
      window.addFlags(WindowManager.LayoutParams.FLAG_SHOW_WHEN_LOCKED or WindowManager.LayoutParams.FLAG_TURN_SCREEN_ON)
    }
    picture = ImageView(this).apply { scaleType = ImageView.ScaleType.FIT_XY }
    taps = FrameLayout(this)
    val root = FrameLayout(this).apply {
      addView(picture)
      addView(taps)
    }
    setContentView(root)
    ViewCompat.setOnApplyWindowInsetsListener(root) { view, insets ->
      val bars = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout())
      view.setPadding(bars.left, bars.top, bars.right, bars.bottom)
      insets
    }
    // Vẽ khi đã biết chỗ rộng bao nhiêu, và vẽ lại khi chỗ đó đổi, như lúc xoay máy.
    taps.addOnLayoutChangeListener { _, left, top, right, bottom, oldLeft, oldTop, oldRight, oldBottom ->
      if (right - left != oldRight - oldLeft || bottom - top != oldBottom - oldTop) taps.post { show() }
    }
    take(intent)
  }

  override fun onNewIntent(intent: Intent) {
    super.onNewIntent(intent)
    take(intent)
  }

  override fun onConfigurationChanged(config: Configuration) {
    super.onConfigurationChanged(config)
    show()
  }

  private fun take(intent: Intent) {
    val bell = intent.getStringExtra(Reminders.BELL)?.let { JSONObject(it) }
    if (bell != null && waiting.none { Reminders.tag(it) == Reminders.tag(bell) }) waiting.add(bell)
    show()
  }

  private fun ask(bell: JSONObject, tap: Any?): JSONObject {
    val density = resources.displayMetrics.density
    val size = org.json.JSONArray().put((taps.width / density).toDouble()).put((taps.height / density).toDouble())
    val card = JSONObject()
      .put("what", bell.getString("what"))
      .put("id", bell.getString("id"))
      .put("at", bell.getLong("at"))
      .put("size", size)
      .put("picking", picking)
      .put("more", waiting.size - 1)
    tap?.let { card.put("tap", it) }
    return JSONObject().put("card", card)
  }

  /** Vẽ thẻ đầu hàng. Không còn thẻ nào thì đóng. */
  private fun show() {
    val bell = waiting.firstOrNull() ?: return finish()
    if (taps.width == 0 || taps.height == 0) return
    Widgets.ask(this, ask(bell, null)) { reply ->
      runOnUiThread {
        if (isFinishing || isDestroyed || waiting.firstOrNull() !== bell) return@runOnUiThread
        val card = reply?.optJSONObject("card")
        when {
          // Không hỏi được Rust: đóng, thông báo vẫn còn đó.
          reply == null -> finish()
          // Việc đã xong hay đã xóa trước khi tới giờ.
          card == null -> done(bell)
          else -> draw(card, reply.getString("theme"))
        }
      }
    }
  }

  private fun draw(card: JSONObject, theme: String) {
    val face = card.getJSONObject("face")
    val night = resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES
    val dark = when (theme) {
      "light" -> 0
      "dark" -> 1
      else -> if (night) 1 else 0
    }
    picture.setImageBitmap(Painter(this, dark).draw(face, taps.width, taps.height))
    findViewById<View>(android.R.id.content).setBackgroundColor(card.getJSONArray("page").getLong(dark).toInt())
    WindowCompat.getInsetsController(window, window.decorView).apply {
      isAppearanceLightStatusBars = dark == 0
      isAppearanceLightNavigationBars = dark == 0
    }
    taps.removeAllViews()
    val scale = taps.width / face.getDouble("w").toFloat()
    for (spot in face.getJSONArray("taps").objects()) {
      val (x, y, w, h) = spot.getJSONArray("at").floats().map { (it * scale).roundToInt() }
      val area = View(this).apply {
        contentDescription = spot.getString("say")
        setBackgroundResource(R.drawable.widget_tap)
        setOnClickListener { press(spot.get("tap")) }
      }
      taps.addView(area, FrameLayout.LayoutParams(w, h).apply {
        leftMargin = x
        topMargin = y
      })
    }
  }

  private fun press(tap: Any) {
    val bell = waiting.firstOrNull() ?: return
    if (tap == "pick") {
      picking = true
      show()
      return
    }
    if (tap is JSONObject && tap.has("open")) return open(bell, tap)
    // Gỡ chỗ bấm ngay, để bấm liền hai cái không trả lời hai lần.
    taps.removeAllViews()
    Reminders.clear(this, bell)
    Widgets.ask(this, ask(bell, tap)) { runOnUiThread { done(bell) } }
  }

  /** Mở app ở đúng việc này. Máy đang khóa thì đợi người dùng mở khóa đã. */
  private fun open(bell: JSONObject, tap: JSONObject) {
    val go = {
      startActivity(Widgets.open(this, tap.opt("open")))
      done(bell)
    }
    val guard = getSystemService(KeyguardManager::class.java)
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O && guard.isKeyguardLocked) {
      guard.requestDismissKeyguard(this, object : KeyguardManager.KeyguardDismissCallback() {
        override fun onDismissSucceeded() = go()
      })
    } else {
      go()
    }
  }

  private fun done(bell: JSONObject) {
    Reminders.clear(this, bell)
    if (!waiting.remove(bell)) return
    picking = false
    if (!isFinishing && !isDestroyed) show()
  }
}
