package app.blitzblitz

import android.app.KeyguardManager
import android.content.Intent
import android.content.res.Configuration
import android.os.Build
import android.os.Bundle
import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.WindowManager
import android.widget.FrameLayout
import android.widget.ImageView
import androidx.activity.enableEdgeToEdge
import androidx.appcompat.app.AppCompatActivity
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import kotlin.math.roundToInt
import org.json.JSONArray
import org.json.JSONObject

/**
 * Tấm nhắc trượt lên từ đáy màn hình, hiện cả trên màn hình khóa. Cao bao nhiêu, vẽ gì, bấm đâu là do Rust tính
 * (`widget/card.rs`), vẽ bằng `Painter` như widget. Phía trên tấm vẫn thấy rõ thứ đang mở, không phủ mờ; bấm vào đó là
 * đóng, thông báo vẫn còn. Nhiều lời nhắc tới cùng lúc thì xếp hàng, cái tới trước lên trước.
 */
class RemindActivity : AppCompatActivity() {
  /** Chỉ luồng giao diện được đổi, bằng cách thay cả danh sách: [Widgets] đọc nó từ luồng khác. */
  @Volatile private var waiting = listOf<JSONObject>()
  private var picking = false
  /** Chỗ của thanh vuốt Android ở đáy, tính bằng px. */
  private var foot = 0
  private lateinit var root: FrameLayout
  private lateinit var sheet: FrameLayout
  private lateinit var picture: ImageView
  private lateinit var taps: FrameLayout

  private val wide get() = root.width - root.paddingLeft - root.paddingRight

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    alive = this
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O_MR1) {
      setShowWhenLocked(true)
      setTurnScreenOn(true)
    } else {
      @Suppress("DEPRECATION")
      window.addFlags(WindowManager.LayoutParams.FLAG_SHOW_WHEN_LOCKED or WindowManager.LayoutParams.FLAG_TURN_SCREEN_ON)
    }
    // Máy đang khóa thì phía sau tấm là hình nền.
    if (getSystemService(KeyguardManager::class.java).isKeyguardLocked) {
      window.addFlags(WindowManager.LayoutParams.FLAG_SHOW_WALLPAPER)
    }
    picture = ImageView(this).apply { scaleType = ImageView.ScaleType.FIT_XY }
    taps = FrameLayout(this)
    sheet = FrameLayout(this).apply {
      // Bấm vào tấm không tính là bấm ra ngoài.
      isClickable = true
      addView(picture)
      addView(taps)
    }
    root = FrameLayout(this).apply {
      setOnClickListener { finish() }
      addView(sheet, FrameLayout.LayoutParams(MATCH_PARENT, 0, Gravity.BOTTOM))
    }
    setContentView(root)
    ViewCompat.setOnApplyWindowInsetsListener(root) { view, insets ->
      val bars = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout())
      if (foot != bars.bottom || view.paddingLeft != bars.left || view.paddingRight != bars.right) {
        foot = bars.bottom
        view.setPadding(bars.left, 0, bars.right, 0)
        view.post { show() }
      }
      insets
    }
    // Vẽ khi đã biết chỗ rộng bao nhiêu, và vẽ lại khi chỗ đó đổi, như lúc xoay máy.
    root.addOnLayoutChangeListener { _, left, top, right, bottom, oldLeft, oldTop, oldRight, oldBottom ->
      if (right - left != oldRight - oldLeft || bottom - top != oldBottom - oldTop) root.post { show() }
    }
    take(intent)
  }

  override fun onStart() {
    super.onStart()
    showing = true
  }

  override fun onStop() {
    showing = false
    super.onStop()
  }

  override fun onDestroy() {
    if (alive === this) alive = null
    super.onDestroy()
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
    if (bell != null && waiting.none { Reminders.tag(it) == Reminders.tag(bell) }) waiting = waiting + bell
    show()
  }

  private fun ask(bell: JSONObject, tap: Any?): JSONObject {
    val density = resources.displayMetrics.density
    val size = JSONArray().put((wide / density).toDouble()).put((root.height / density).toDouble())
    val card = Reminders.which(bell)
      .put("size", size)
      .put("foot", (foot / density).toDouble())
      .put("picking", picking)
      .put("more", waiting.size - 1)
    val ask = JSONObject().put("card", card)
    if (tap == null) return ask
    card.put("tap", tap)
    // Đợi một chút xem máy khác đã trả lời chưa. Lâu hơn thì tấm trông như bị treo.
    return ask.put("fresh", 800)
  }

  /** Vẽ thẻ đầu hàng. Không còn thẻ nào thì đóng. */
  private fun show() {
    val bell = waiting.firstOrNull() ?: return finish()
    if (wide <= 0 || root.height == 0) return
    Widgets.ask(this, ask(bell, null)) { reply ->
      runOnUiThread {
        if (isFinishing || isDestroyed || waiting.firstOrNull() !== bell) return@runOnUiThread
        val face = reply?.optJSONObject("card")
        when {
          // Không hỏi được Rust: đóng, thông báo vẫn còn đó.
          reply == null -> finish()
          // Việc đã xong hay đã xóa trước khi tới giờ.
          face == null -> done(bell)
          else -> draw(face, reply.getString("theme"))
        }
      }
    }
  }

  private fun draw(face: JSONObject, theme: String) {
    val night = resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES
    val dark = when (theme) {
      "light" -> 0
      "dark" -> 1
      else -> if (night) 1 else 0
    }
    val width = wide
    val scale = width / face.getDouble("w").toFloat()
    val tall = (face.getDouble("h") * scale).roundToInt()
    // Lần đầu thì tấm trượt từ dưới lên.
    val rising = sheet.layoutParams.height == 0
    sheet.layoutParams = sheet.layoutParams.apply { height = tall }
    picture.setImageBitmap(Painter(this, dark).draw(face, width, tall))
    if (rising) {
      sheet.translationY = tall.toFloat()
      sheet.animate().translationY(0f).setDuration(220).start()
    }
    WindowCompat.getInsetsController(window, window.decorView).apply {
      // Thanh trên nằm trên hình nền hay màn hình chính nên để chữ trắng như hai nơi đó, thanh dưới nằm trên tấm.
      isAppearanceLightStatusBars = false
      isAppearanceLightNavigationBars = dark == 0
    }
    taps.removeAllViews()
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
    if (bell !in waiting) return
    waiting = waiting - bell
    picking = false
    if (!isFinishing && !isDestroyed) show()
  }

  companion object {
    /** Tấm đang sống, nếu có. Chỉ có một, vì `singleInstance`. */
    @Volatile private var alive: RemindActivity? = null

    /** Tấm đang ở ngay trước mắt. */
    @Volatile var showing = false
      private set

    /** Các lời nhắc đang chờ trên tấm. */
    fun waiting(): List<JSONObject> = alive?.waiting.orEmpty()

    /** Lời nhắc này vừa được trả lời ở thông báo hay ở máy khác: gỡ khỏi hàng, kẻo trả lời lần nữa. */
    fun answered(bell: JSONObject) {
      val card = alive ?: return
      card.runOnUiThread {
        card.waiting.firstOrNull { Reminders.tag(it) == Reminders.tag(bell) }?.let { card.done(it) }
      }
    }
  }
}
