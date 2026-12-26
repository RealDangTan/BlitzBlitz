package app.blitzblitz

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.BitmapShader
import android.graphics.Canvas
import android.graphics.Matrix
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RectF
import android.graphics.Shader
import android.text.TextPaint
import android.text.TextUtils
import androidx.core.content.res.ResourcesCompat
import androidx.core.graphics.PathParser
import kotlin.math.max
import org.json.JSONArray
import org.json.JSONObject

/** Vẽ lại danh sách nét mà `shell/src/widget/paint.rs` đã tính. `theme` là 0 cho bản sáng, 1 cho bản tối. */
class Painter(private val context: Context, private val theme: Int) {
  private val brush = Paint(Paint.ANTI_ALIAS_FLAG).apply {
    strokeCap = Paint.Cap.ROUND
    strokeJoin = Paint.Join.ROUND
  }

  fun draw(face: JSONObject, w: Int, h: Int): Bitmap {
    val out = Bitmap.createBitmap(max(1, w), max(1, h), Bitmap.Config.ARGB_8888)
    val canvas = Canvas(out)
    canvas.scale(w / face.float("w"), h / face.float("h"))
    for (op in face.getJSONArray("ops").objects()) {
      when (op.getString("op")) {
        "push" -> push(canvas, op)
        "bend" -> bend(canvas, op)
        "pop" -> canvas.restore()
        "block" -> {
          val r = op.float("r")
          canvas.drawRoundRect(op.area(), r, r, fill(op.getJSONArray("fill")))
        }
        "path" -> path(canvas, op)
        "text" -> text(canvas, op)
        "image" -> image(canvas, op, w / face.float("w"))
      }
    }
    return out
  }

  private fun push(canvas: Canvas, op: JSONObject) {
    val (turn, cx, cy) = op.getJSONArray("turn").floats()
    val (x, y, scale) = op.getJSONArray("shift").floats()
    canvas.save()
    canvas.rotate(turn, cx, cy)
    canvas.translate(x, y)
    canvas.scale(scale, scale)
    op.optJSONArray("clip")?.floats()?.let { (left, top, wide, tall, r) ->
      canvas.clipPath(Path().apply { addRoundRect(RectF(left, top, left + wide, top + tall), r, r, Path.Direction.CW) })
    }
  }

  private fun bend(canvas: Canvas, op: JSONObject) {
    val (x, y) = op.getJSONArray("shift").floats()
    val (sx, sy) = op.getJSONArray("scale").floats()
    canvas.save()
    canvas.translate(x, y)
    canvas.scale(sx, sy)
    if (!op.isNull("clip")) shape(op.getString("clip"))?.let { canvas.clipPath(it) }
  }

  private fun path(canvas: Canvas, op: JSONObject) {
    val shape = shape(op.getString("d")) ?: return
    op.optJSONArray("fill")?.let { canvas.drawPath(shape, fill(it)) }
    op.optJSONArray("line")?.let { canvas.drawPath(shape, line(it, op.float("wide"))) }
  }

  /** Nét của Board do người dùng vẽ, nên một nét hỏng chỉ được bỏ qua chính nó. */
  @SuppressLint("RestrictedApi")
  private fun shape(d: String): Path? = try {
    PathParser.createPathFromPathData(d)
  } catch (_: RuntimeException) {
    null
  }

  private fun text(canvas: Canvas, op: JSONObject) {
    val (x, y, w, h) = op.getJSONArray("at").floats()
    val glyph = op.optJSONObject("glyph")
    val lead = glyph?.let { it.float("size") + it.float("gap") } ?: 0f
    val room = max(1f, w - lead)
    val rows = op.getInt("rows")
    val text = op.getString("text").replace(Regex("\\s+"), " ").trim()
    val pen = TextPaint(Paint.ANTI_ALIAS_FLAG or Paint.SUBPIXEL_TEXT_FLAG).apply {
      typeface = ResourcesCompat.getFont(context, FONTS.getValue(op.getString("font")))
      textSize = op.float("size")
      color = ink(op.getJSONArray("ink"))
      isStrikeThruText = op.getBoolean("strike")
    }
    val full = pen.measureText(text)
    if (rows == 1 && full > room) pen.textSize = max(op.float("least"), pen.textSize * room / full)

    val lines = wrap(text, pen, room, rows)
    val line = op.float("line")
    val side = op.float("side")
    val top = if (op.getBoolean("middle")) y + (h - line * lines.size) / 2 else y
    val metrics = pen.fontMetrics
    val base = (line - (metrics.descent - metrics.ascent)) / 2 - metrics.ascent
    lines.forEachIndexed { i, words ->
      val left = x + (room - pen.measureText(words)) * side
      if (i == 0 && glyph != null) icon(canvas, glyph, left, top + (line - glyph.float("size")) / 2)
      canvas.drawText(words, left + lead, top + i * line + base, pen)
    }
  }

  /** Ngắt dòng ở dấu cách. Dòng cuối không đủ chỗ thì có dấu ba chấm. */
  private fun wrap(text: String, pen: TextPaint, room: Float, rows: Int): List<String> {
    val out = mutableListOf<String>()
    var rest = text
    while (rest.isNotEmpty()) {
      if (out.size == rows - 1) {
        out += TextUtils.ellipsize(rest, pen, room, TextUtils.TruncateAt.END).toString()
        break
      }
      var cut = pen.breakText(rest, true, room, null).coerceAtLeast(1)
      if (cut < rest.length) rest.lastIndexOf(' ', cut).let { if (it > 0) cut = it }
      out += rest.substring(0, cut).trim()
      rest = rest.substring(cut).trim()
    }
    return out
  }

  private fun icon(canvas: Canvas, glyph: JSONObject, x: Float, y: Float) {
    val pen = line(glyph.getJSONArray("line"), glyph.float("wide"))
    canvas.save()
    canvas.translate(x, y)
    canvas.scale(glyph.float("size") / 24, glyph.float("size") / 24)
    for (stroke in glyph.getJSONArray("strokes").arrays()) shape(stroke.getString(0))?.let { canvas.drawPath(it, pen) }
    canvas.restore()
  }

  /** Ảnh phủ kín khung, thừa thì cắt đều hai bên. Không đọc được thì để trống: bên dưới đã có sẵn một ô màu. */
  private fun image(canvas: Canvas, op: JSONObject, scale: Float) {
    val at = op.area()
    val file = op.getString("file")
    val options = BitmapFactory.Options().apply { inJustDecodeBounds = true }
    BitmapFactory.decodeFile(file, options)
    if (options.outWidth <= 0 || options.outHeight <= 0) return
    options.inJustDecodeBounds = false
    options.inSampleSize = 1
    while (options.outWidth / options.inSampleSize > at.width() * scale * 3 && options.outHeight / options.inSampleSize > at.height() * scale * 3) {
      options.inSampleSize *= 2
    }
    val picture = BitmapFactory.decodeFile(file, options) ?: return
    val fit = max(at.width() / picture.width, at.height() / picture.height)
    val pen = Paint(Paint.ANTI_ALIAS_FLAG or Paint.FILTER_BITMAP_FLAG)
    pen.shader = BitmapShader(picture, Shader.TileMode.CLAMP, Shader.TileMode.CLAMP).apply {
      setLocalMatrix(Matrix().apply {
        setScale(fit, fit)
        postTranslate(at.centerX() - picture.width * fit / 2, at.centerY() - picture.height * fit / 2)
      })
    }
    canvas.drawRoundRect(at, op.float("r"), op.float("r"), pen)
  }

  private fun fill(pair: JSONArray) = brush.apply {
    style = Paint.Style.FILL
    color = ink(pair)
  }

  private fun line(pair: JSONArray, wide: Float) = brush.apply {
    style = Paint.Style.STROKE
    strokeWidth = wide
    color = ink(pair)
  }

  private fun ink(pair: JSONArray) = pair.getLong(theme).toInt()

  private fun JSONObject.float(name: String) = getDouble(name).toFloat()

  private fun JSONObject.area(): RectF {
    val (x, y, w, h) = getJSONArray("at").floats()
    return RectF(x, y, x + w, y + h)
  }

  private companion object {
    val FONTS = mapOf("baloo" to R.font.baloo_2, "nunito" to R.font.nunito, "hand" to R.font.patrick_hand)
  }
}
