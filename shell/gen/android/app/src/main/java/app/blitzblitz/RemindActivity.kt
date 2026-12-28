package app.blitzblitz

import android.app.KeyguardManager
import android.content.Intent
import android.content.res.Configuration
import android.os.Build
import android.os.Bundle
import android.os.SystemClock
import android.text.InputType
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.WindowManager
import android.view.inputmethod.InputMethodManager
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.ImageView
import androidx.activity.enableEdgeToEdge
import androidx.appcompat.app.AppCompatActivity
import androidx.core.content.res.ResourcesCompat
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import kotlin.math.max
import kotlin.math.roundToInt
import org.json.JSONArray
import org.json.JSONObject

/**
 * Tấm nhắc trượt lên từ đáy màn hình, hiện cả trên màn hình khóa. Cao bao nhiêu, vẽ gì, bấm đâu là do Rust tính
 * (`widget/card.rs`), vẽ bằng `Painter` như widget. Nhiều lời nhắc tới cùng lúc thì xếp hàng, cái tới trước lên trước.
 *
 * Tấm của một việc chỉ cao một phần màn hình. Phía trên nó vẫn thấy rõ thứ đang mở, không phủ mờ; bấm vào đó là đóng, thông
 * báo vẫn còn. Tấm của một Habit thì phủ cả màn hình: nhấn giữ bong bóng ([HoldBubble]) để ghi, ăn mừng một lát, rồi kể lại
 * ngay ở đó nếu Habit bật "Nhật ký". Đóng bằng đường nào thì phần đã viết cũng được lưu, trừ nút "Bỏ qua".
 */
class RemindActivity : AppCompatActivity() {
  /** Chỉ luồng giao diện được đổi, bằng cách thay cả danh sách: [Widgets] đọc nó từ luồng khác. */
  @Volatile private var waiting = listOf<JSONObject>()
  /** Habit vừa ghi xong, đang ăn mừng hay đang kể lại. */
  private var after: After? = null
  private var picking = false
  /** Đếm số lần vẽ lại, để câu trả lời tới muộn không đè lên hình mới hơn. */
  private var turn = 0
  /** Tấm đang ở ngay trước mắt. */
  private var shown = false
  /** Chỗ của thanh trạng thái ở trên, và của thanh vuốt hay bàn phím ở đáy, tính bằng px. */
  private var head = 0
  private var foot = 0
  private lateinit var root: FrameLayout
  private lateinit var sheet: FrameLayout
  private lateinit var picture: ImageView
  private lateinit var stage: HoldBubble
  private lateinit var taps: FrameLayout
  private lateinit var field: EditText

  private val wide get() = root.width - root.paddingLeft - root.paddingRight

  /** Lời nhắc đang hiện. */
  private val current get() = after?.bell ?: waiting.firstOrNull()

  /** Lời nhắc của [bell] đã rời [waiting], vì ghi xong là nó hết hạn mà tấm thì còn ở lại. */
  private class After(val bell: JSONObject) {
    var prize = ""
    /** Ngày được mời kể lại. Trống là không mời. */
    var day: String? = null
    var telling = false
    var feel = 0
    /** Đã lưu một lần, nên xóa hết chữ thì cũng phải lưu. */
    var saved = false

    /** `Step` của `widget/hold.rs`. */
    val step: JSONObject get() = if (telling) JSONObject().put("tell", feel) else JSONObject().put("won", prize)
  }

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
    stage = HoldBubble(this, ::held)
    taps = FrameLayout(this)
    field = EditText(this).apply {
      background = null
      setPadding(0, 0, 0, 0)
      gravity = Gravity.TOP
      inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_MULTI_LINE or InputType.TYPE_TEXT_FLAG_CAP_SENTENCES
      typeface = ResourcesCompat.getFont(context, R.font.nunito)
      visibility = View.GONE
    }
    sheet = FrameLayout(this).apply {
      // Bấm vào tấm không tính là bấm ra ngoài.
      isClickable = true
      addView(picture)
      addView(stage)
      addView(taps)
      addView(field)
    }
    root = FrameLayout(this).apply {
      setOnClickListener { finish() }
      addView(sheet, FrameLayout.LayoutParams(MATCH_PARENT, 0, Gravity.BOTTOM))
    }
    setContentView(root)
    ViewCompat.setOnApplyWindowInsetsListener(root) { view, insets ->
      val bars = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout())
      val low = max(bars.bottom, insets.getInsets(WindowInsetsCompat.Type.ime()).bottom)
      if (head != bars.top || foot != low || view.paddingLeft != bars.left || view.paddingRight != bars.right) {
        head = bars.top
        foot = low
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
    shown = true
  }

  /** Android luôn gọi hàm này sau khi mở tấm, và sau mỗi [onNewIntent]. */
  override fun onResume() {
    super.onResume()
    coming = 0
  }

  override fun onStop() {
    shown = false
    keep()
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
      .put("top", (head / density).toDouble())
      .put("foot", (foot / density).toDouble())
      .put("step", after?.step ?: "ask")
      .put("picking", picking)
      .put("more", waiting.count { it !== bell })
    val ask = JSONObject().put("card", card)
    if (tap == null) return ask
    card.put("tap", tap)
    // Đợi một chút xem máy khác đã trả lời chưa. Lâu hơn thì tấm trông như bị treo.
    return ask.put("fresh", 800)
  }

  /** Vẽ lời nhắc đang hiện. Không còn cái nào thì đóng. */
  private fun show() {
    val bell = current ?: return finish()
    if (wide <= 0 || root.height == 0) return
    val mine = ++turn
    Widgets.ask(this, ask(bell, null)) { reply ->
      runOnUiThread {
        if (isFinishing || isDestroyed || mine != turn) return@runOnUiThread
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
    val painter = Painter(this, dark)
    val page = painter.draw(face, width, tall)
    val hold = face.optJSONObject("hold")
    picture.setImageBitmap(if (hold == null) page else null)
    stage.visibility = if (hold == null) View.GONE else View.VISIBLE
    if (hold != null) {
      val bubble = hold.getJSONObject("bubble")
      val size = (bubble.getDouble("w") * scale).roundToInt()
      val inks = hold.getJSONArray("inks").arrays().map { it.getLong(dark).toInt() }
      val say = if (hold.getBoolean("open")) bubble else face
      stage.show(hold, page, painter.draw(bubble, size, size), inks, scale, say.getString("say"))
    }
    place(hold?.optJSONObject("field"), scale, dark)
    if (rising) {
      sheet.translationY = tall.toFloat()
      sheet.animate().translationY(0f).setDuration(220).start()
    }
    WindowCompat.getInsetsController(window, window.decorView).apply {
      // Tấm của Habit nằm dưới cả hai thanh. Tấm của việc thì thanh trên nằm trên hình nền hay màn hình chính, nên để chữ
      // trắng như hai nơi đó.
      isAppearanceLightStatusBars = hold != null && dark == 0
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

  /** Đặt ô viết nhật ký vào khung mà Rust đã vẽ sẵn. */
  private fun place(spot: JSONObject?, scale: Float, dark: Int) {
    field.visibility = if (spot == null) View.GONE else View.VISIBLE
    if (spot == null) return
    val (x, y, w, h) = spot.getJSONArray("at").floats().map { (it * scale).roundToInt() }
    field.layoutParams = FrameLayout.LayoutParams(w, h).apply {
      leftMargin = x
      topMargin = y
    }
    field.hint = spot.getString("hint")
    field.setTextColor(spot.getJSONArray("ink").getLong(dark).toInt())
    field.setHintTextColor(spot.getJSONArray("pale").getLong(dark).toInt())
    field.setTextSize(TypedValue.COMPLEX_UNIT_PX, 17 * scale)
  }

  private fun press(tap: Any) {
    val bell = current ?: return
    if (tap == "pick") {
      picking = true
      show()
      return
    }
    if (tap is JSONObject && tap.has("open")) return open(bell, tap)
    after?.let {
      if (tap is JSONObject && tap.has("feel")) {
        it.feel = tap.getInt("feel")
        return show()
      }
      if (tap == "skip") {
        it.feel = 0
        field.text.clear()
      }
      return done(bell)
    }
    // Gỡ chỗ bấm ngay, để bấm liền hai cái không trả lời hai lần.
    taps.removeAllViews()
    Reminders.clear(this, bell)
    Widgets.ask(this, ask(bell, tap)) { runOnUiThread { done(bell) } }
  }

  /** Đã nhấn giữ bong bóng đủ lâu: ghi, ăn mừng, rồi kể lại nếu được mời. */
  private fun held() {
    val bell = waiting.firstOrNull() ?: return
    val ask = ask(bell, JSONObject().put("press", bell.getString("id")))
    val now = After(bell)
    after = now
    waiting = waiting - bell
    picking = false
    turn++
    taps.removeAllViews()
    Reminders.clear(this, bell)
    Widgets.ask(this, ask) { reply ->
      runOnUiThread {
        if (after !== now) return@runOnUiThread
        // Không ghi được, hoặc máy khác vừa ghi trước rồi.
        val won = reply?.optJSONObject("won") ?: return@runOnUiThread done(bell)
        now.prize = won.getString("prize")
        now.day = won.opt("day") as? String
        show()
        root.postDelayed({ if (after === now) next(now) }, HoldBubble.CHEER)
      }
    }
  }

  private fun next(now: After) {
    if (now.day == null) return done(now.bell)
    now.telling = true
    show()
  }

  /** Lưu phần nhật ký đang có trên tấm. Lưu lại lần nữa thì chỉ thay lời kể của đúng ngày đó. */
  private fun keep() {
    val now = after?.takeIf { it.telling } ?: return
    val text = field.text.toString().trim()
    if (now.feel == 0 && text.isEmpty() && !now.saved) return
    now.saved = true
    val log = JSONObject().put("day", now.day).put("feel", now.feel).put("text", text)
    val card = Reminders.which(now.bell).put("tap", JSONObject().put("log", log))
    Widgets.ask(this, JSONObject().put("card", card)) {}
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
    val seen = bell === current
    if (!seen && bell !in waiting) return
    if (bell === after?.bell) {
      keep()
      after = null
      field.text.clear()
      getSystemService(InputMethodManager::class.java).hideSoftInputFromWindow(field.windowToken, 0)
    }
    waiting = waiting - bell
    if (seen) {
      picking = false
      stage.reset()
    }
    if (!isFinishing && !isDestroyed) show()
  }

  companion object {
    /** Tấm đang sống, nếu có. Chỉ có một, vì `singleInstance`. */
    @Volatile private var alive: RemindActivity? = null

    /** Android không báo khi nó chặn không cho mở tấm, nên chỉ đợi tấm hiện chừng này, tính bằng mili giây. */
    private const val SOON = 5_000

    /** Tấm vừa được gọi mở thì đợi nó tới lúc này, theo `elapsedRealtime`. Chỉ luồng giao diện đọc và đổi. */
    private var coming = 0L

    /**
     * Tấm đang ở trước mắt, hoặc sắp hiện. Phải tính cả lúc sắp hiện: Android coi tấm là thứ đang mở từ trước khi tấm kịp
     * hiện, nên lời nhắc cùng giờ tới đúng lúc đó sẽ tưởng người dùng đang ở app khác và không vào hàng.
     */
    val showing get() = alive?.shown == true || SystemClock.elapsedRealtime() < coming

    /** Vừa gọi mở tấm. */
    fun called() {
      coming = SystemClock.elapsedRealtime() + SOON
    }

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
