package app.blitzblitz

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RadialGradient
import android.graphics.RectF
import android.graphics.Shader
import android.os.Build
import android.os.SystemClock
import android.os.VibrationEffect
import android.os.Vibrator
import android.provider.Settings
import android.view.MotionEvent
import android.view.View
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.exp
import kotlin.math.hypot
import kotlin.math.max
import kotlin.math.min
import kotlin.math.sin
import org.json.JSONObject

/**
 * Tấm nhắc của Habit: nền, tia sáng, chữ, và bong bóng nhấn giữ. Giữ tới đâu hào quang vàng dâng lên tới đó, đủ thì bung ra.
 * Cùng dáng với `ui/parts/src/habit_pop.rs`, nhưng vẽ ở đây vì lúc này app có thể đang đóng. Chữ, màu, chỗ đứng và hình
 * bong bóng là do Rust tính (`widget/hold.rs`), lớp này chỉ lo phần cử động.
 */
@SuppressLint("ViewConstructor")
class HoldBubble(context: Context, private val onHeld: () -> Unit) : View(context) {
  private val brush = Paint(Paint.ANTI_ALIAS_FLAG or Paint.FILTER_BITMAP_FLAG)
  private val motor: Vibrator? = context.getSystemService(Vibrator::class.java)
  /** Người dùng tắt hoạt ảnh của máy thì chỉ còn vòng vàng khép lại. */
  private val calm = Settings.Global.getFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f) == 0f
  /** Bao nhiêu px cho một đơn vị của Rust. */
  private var unit = 1f

  private var page: Bitmap? = null
  private var bubble: Bitmap? = null
  /** Tâm và bán kính đang vẽ, và nơi chúng đang đi tới. */
  private val at = FloatArray(3)
  private var goal = FloatArray(3)
  private var face = 0
  private var back: Shader? = null
  private var rays: Shader? = null
  private var gold: Shader? = null
  private var glow: Shader? = null

  /** Còn chờ nhấn giữ. */
  private var open = false
  /** Các mốc theo `uptimeMillis`, 0 là không có. */
  private var pressed = 0L
  private var freed = 0L
  private var won = 0L
  private var drawn = 0L
  /** Hào quang đang sáng tới đâu, và trang chữ đang rõ tới đâu, từ 0 tới 1. */
  private var heat = 0f
  private var shown = 1f
  /** Vừa ghi xong mà chữ của bước mới chưa tới. */
  private var waiting = false
  /** Lần [show] tới là của một lời nhắc khác. */
  private var fresh = true
  private val from = FloatArray(2)
  private val full = Runnable { win() }

  init {
    accessibilityLiveRegion = ACCESSIBILITY_LIVE_REGION_POLITE
    // Trình đọc màn hình và bàn phím không giữ được, nên một cú bấm của chúng là đủ.
    setOnClickListener { win() }
  }

  /** Hiện một bước của tấm. `inks` là màu của Habit ở đúng bản sáng hay tối. */
  fun show(hold: JSONObject, page: Bitmap, bubble: Bitmap, inks: List<Int>, unit: Float, say: String) {
    val spot = hold.getJSONArray("at").floats().map { it * unit }.toFloatArray()
    // Lần đầu thì đứng ngay vào chỗ, sau đó thì trượt tới. Bong bóng vừa hiện lại thì cũng không bay từ xa tới.
    if (fresh || at[2] < 1f) spot.copyInto(at)
    fresh = false
    goal = spot
    // Sang bước khác thì chữ mới hiện dần.
    if (contentDescription != say) shown = 0f
    this.unit = unit
    this.page = page
    this.bubble = bubble
    open = hold.getBoolean("open") && won == 0L
    if (!open) {
      cancel()
      waiting = false
    }
    isClickable = open
    contentDescription = say
    val (halo, tint, paper, face) = inks
    this.face = face
    val far = 640 * unit
    back = RadialGradient(page.width / 2f, page.height * .38f, max(page.width, page.height) * .75f, intArrayOf(halo, tint, paper), floatArrayOf(0f, .44f, 1f), Shader.TileMode.CLAMP)
    rays = fan(halo, far)
    gold = fan(GOLD, far)
    glow = RadialGradient(0f, 0f, 1f, intArrayOf(GOLD, GOLD, clear(GOLD)), floatArrayOf(0f, .45f, 1f), Shader.TileMode.CLAMP)
    invalidate()
  }

  /** Lời nhắc khác sắp lên: quên mọi thứ của lời nhắc cũ. */
  fun reset() {
    cancel()
    open = false
    waiting = false
    won = 0
    freed = 0
    heat = 0f
    fresh = true
  }

  private fun fan(ink: Int, far: Float) =
    RadialGradient(0f, 0f, far, intArrayOf(ink, ink, clear(ink)), floatArrayOf(0f, .18f, .96f), Shader.TileMode.CLAMP)

  private fun clear(ink: Int) = ink and 0xffffff

  // --- Nhấn giữ ---

  @SuppressLint("ClickableViewAccessibility")
  override fun onTouchEvent(e: MotionEvent): Boolean {
    if (!open) return true
    when (e.actionMasked) {
      MotionEvent.ACTION_DOWN -> if (hypot(e.x - at[0], e.y - at[1]) <= at[2] + 14 * unit) {
        from[0] = e.x
        from[1] = e.y
        pressed = SystemClock.uptimeMillis()
        freed = 0
        postDelayed(full, WAIT + FILL)
        buzz(RISE)
        invalidate()
      }
      MotionEvent.ACTION_MOVE -> if (pressed > 0 && hypot(e.x - from[0], e.y - from[1]) > SLIP * unit) cancel()
      MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> cancel()
    }
    return true
  }

  /** Thả sớm hoặc trượt ra ngoài: hào quang rút về, không ghi gì. */
  private fun cancel() {
    if (pressed == 0L) return
    pressed = 0
    freed = SystemClock.uptimeMillis()
    removeCallbacks(full)
    motor?.cancel()
    invalidate()
  }

  private fun win() {
    if (!open) return
    open = false
    isClickable = false
    waiting = true
    pressed = 0
    removeCallbacks(full)
    won = SystemClock.uptimeMillis()
    buzz(DONE)
    invalidate()
    onHeld()
  }

  private fun buzz(beats: LongArray) {
    val motor = motor ?: return
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
      motor.vibrate(VibrationEffect.createWaveform(beats, -1))
    } else {
      @Suppress("DEPRECATION")
      motor.vibrate(beats, -1)
    }
  }

  override fun onDetachedFromWindow() {
    cancel()
    super.onDetachedFromWindow()
  }

  // --- Vẽ ---

  override fun onDraw(canvas: Canvas) {
    val page = page ?: return
    val now = SystemClock.uptimeMillis()
    val step = min(64L, now - drawn).toFloat()
    drawn = now
    val held = if (pressed > 0) now - pressed - WAIT else -1L
    val since = if (won > 0) now - won else Long.MAX_VALUE
    val hot = held >= 0 || since < CHEER
    heat = if (hot) min(1f, heat + step / FILL) else max(0f, heat - step / 300f)
    // Vừa ghi xong thì chữ cũ mờ đi, chữ mới hiện lên khi Rust đã trả lời.
    shown = if (waiting) max(0f, shown - step / 160f) else min(1f, shown + step / 220f)
    val near = if (calm) 1f else 1 - exp(-step / 90f)
    for (i in at.indices) at[i] += (goal[i] - at[i]) * near

    fill(back, 255)
    canvas.drawPaint(brush)
    canvas.save()
    canvas.translate(at[0], at[1])
    if (at[2] > 1f) light(canvas, now)
    canvas.restore()

    fill(null, (255 * shown).toInt())
    canvas.drawBitmap(page, null, RectF(0f, 0f, width.toFloat(), height.toFloat()), brush)

    if (at[2] > 1f) {
      canvas.save()
      canvas.translate(at[0], at[1])
      ball(canvas, now, held, since)
      if (held >= 0) charge(canvas, now, held)
      if (since < BURST && !calm) burst(canvas, since.toFloat())
      canvas.restore()
    }
    if (since < 550 && !calm) canvas.drawColor(alpha(GOLD, .7f * (1 - since / 550f)))
    // Tia sáng luôn quay, nên lúc nào cũng còn khung hình sau, trừ khi máy tắt hoạt ảnh và không còn gì đang đổi.
    if (!calm || hot || heat > 0 || shown < 1) postInvalidateOnAnimation()
  }

  private fun light(canvas: Canvas, now: Long) {
    wedges(canvas, rays, 178, now / 46_000f)
    if (heat > 0) wedges(canvas, gold, (190 * heat).toInt(), now / 11_000f)
    val size = (at[2] + 110 * unit) * (.72f + .28f * heat)
    canvas.save()
    canvas.scale(size, size)
    fill(glow, (255 * (.35f + .6f * heat)).toInt())
    canvas.drawCircle(0f, 0f, 1f, brush)
    canvas.restore()
  }

  private val wedge = Path()

  /** Mười sáu tia, quay `turns` vòng. */
  private fun wedges(canvas: Canvas, shade: Shader?, alpha: Int, turns: Float) {
    val far = 640 * unit
    val box = RectF(-far, -far, far, far)
    wedge.rewind()
    for (i in 0 until 16) {
      wedge.moveTo(0f, 0f)
      wedge.arcTo(box, i * 22.5f, 9f)
      wedge.close()
    }
    canvas.save()
    if (!calm) canvas.rotate(turns % 1 * 360)
    fill(shade, alpha)
    canvas.drawPath(wedge, brush)
    canvas.restore()
  }

  private fun ball(canvas: Canvas, now: Long, held: Long, since: Long) {
    val picture = bubble ?: return
    if (open && pressed == 0L && !calm) {
      // Vòng vàng lan ra đều đều, như mời nhấn vào.
      val part = min(1f, now % 2_200 / 1_540f)
      ring(canvas, (at[2] + 14 * unit) * (.96f + .36f * part), 5 * unit, alpha(GOLD, .7f * (1 - part)))
    }
    val squash = if (held > 0) .07f * min(1f, held / FILL.toFloat()) else 0f
    val slack = if (freed > 0) spring((now - freed) / 450f) * .07f else 0f
    val pop = if (since < 900 && !calm) spring(since / 620f) * -.18f else 0f
    val size = 1 - squash - slack - pop
    canvas.save()
    if (held > 400 && !calm) canvas.translate(sin(now / 9f) * 1.8f * unit, cos(now / 7f) * 1.4f * unit)
    canvas.scale(size, size)
    // Rust chừa quanh bong bóng một khoảng cho vòng Daily goal, nên hình rộng hơn bong bóng.
    val half = at[2] + RIM * unit
    fill(null, 255)
    canvas.drawBitmap(picture, null, RectF(-half, -half, half, half), brush)
    canvas.restore()
  }

  /** Từ 1 về 0, nảy qua nảy lại một chút. */
  private fun spring(part: Float) = if (part >= 1) 0f else (1 - part) * cos(part * 3 * PI.toFloat())

  /** Đốm sáng bay vào, và vòng vàng khép lại dần. */
  private fun charge(canvas: Canvas, now: Long, held: Long) {
    val r = at[2]
    if (!calm) {
      for (i in 0 until 16) {
        val time = 500 + i % 4 * 90
        val part = (now + i * 67) % time / time.toFloat()
        val far = r + unit * (130 - 120 * part * part)
        val turn = Math.toRadians(i * 22.5 + i % 3 * 6).toFloat()
        val ink = intArrayOf(GOLD, Color.WHITE, face, AMBER)[i % 4]
        fill(null, 255)
        brush.color = alpha(ink, if (part < .3f) part / .3f else 1 - (part - .3f) / .7f)
        canvas.drawCircle(cos(turn) * far, sin(turn) * far, (3 + i % 3 * 1.5f) * unit * (.5f + .6f * part), brush)
      }
    }
    val out = r + 20 * unit
    stroke(8 * unit, GOLD)
    canvas.drawArc(RectF(-out, -out, out, out), -90f, 360 * min(1f, held / FILL.toFloat()), false, brush)
  }

  /** Ba vòng sóng lan ra và một chùm giấy màu. */
  private fun burst(canvas: Canvas, since: Float) {
    val r = goal[2]
    for (i in 0 until 3) {
      val part = (since - i * 130) / 850f
      if (part !in 0f..1f) continue
      val ease = 1 - (1 - part) * (1 - part) * (1 - part)
      val ink = intArrayOf(GOLD, Color.WHITE, face)[i]
      ring(canvas, r * (1 + 1.4f * ease), 12 * unit * (1 - part) + unit, alpha(ink, .95f * (1 - part)))
    }
    for (i in 0 until 34) {
      val part = since / (1_000 + i % 5 * 130)
      if (part >= 1) continue
      val ease = 1 - (1 - part) * (1 - part) * (1 - part)
      val turn = Math.toRadians(i * 360.0 / 34 + i % 5 * 3).toFloat()
      val far = r + ease * unit * (90 + i * 37 % 11 * 14)
      val wide = (8 + i % 4 * 3) * unit * (1 - .5f * part) / 2
      val tall = if (i % 3 == 0) wide else wide * 1.7f
      canvas.save()
      canvas.translate(cos(turn) * far, sin(turn) * far)
      canvas.rotate((160 + i * 53 % 300) * ease)
      fill(null, 255)
      brush.color = alpha(BITS[i % BITS.size], min(1f, (1 - part) / .3f))
      val round = if (i % 3 == 0) wide else 3 * unit
      canvas.drawRoundRect(RectF(-wide, -tall, wide, tall), round, round, brush)
      canvas.restore()
    }
  }

  private fun ring(canvas: Canvas, r: Float, wide: Float, ink: Int) {
    stroke(wide, ink)
    canvas.drawCircle(0f, 0f, r, brush)
  }

  private fun fill(shade: Shader?, alpha: Int) {
    brush.style = Paint.Style.FILL
    brush.shader = shade
    brush.color = Color.BLACK
    brush.alpha = alpha
  }

  private fun stroke(wide: Float, ink: Int) {
    brush.style = Paint.Style.STROKE
    brush.strokeCap = Paint.Cap.ROUND
    brush.strokeWidth = wide
    brush.shader = null
    brush.color = ink
  }

  private fun alpha(ink: Int, by: Float) = clear(ink) or ((255 * by.coerceIn(0f, 1f)).toInt() shl 24)

  companion object {
    /** Ăn mừng bấy lâu rồi mới sang bước kế, tính bằng mili giây. */
    const val CHEER = 1_700L

    /** Chạm bấy lâu mới bắt đầu đầy, rồi giữ thêm bấy lâu thì ghi. Như `habit_pop.rs`. */
    private const val WAIT = 100L
    private const val FILL = 800L
    /** Giấy bắn xong. */
    private const val BURST = 1_540L
    /** Ngón tay được xê dịch chừng này mà vẫn tính là giữ yên. */
    private const val SLIP = 26
    /** Như `RIM` của `widget/hold.rs`. */
    private const val RIM = 14
    private const val GOLD = 0xffffd21f.toInt()
    private const val AMBER = 0xffffb400.toInt()
    private val BITS = longArrayOf(0xffffd21f, 0xffff8a65, 0xff5fdd9d, 0xffffd21f, 0xff4cc3ff, 0xffff8fc0, 0xffc794ff).map { it.toInt() }

    /** Rung dồn dần trong lúc giữ, rồi một cái thật đã khi ghi xong: nghỉ, rung, nghỉ, rung... */
    private val RISE = longArrayOf(100, 8, 130, 10, 110, 14, 95, 18, 80, 24, 60, 32, 45, 60)
    private val DONE = longArrayOf(0, 90, 50, 140)
  }
}
