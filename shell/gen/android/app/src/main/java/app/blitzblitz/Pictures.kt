package app.blitzblitz

import android.content.ContentValues
import android.content.Context
import android.os.Build
import android.os.Environment
import android.provider.MediaStore
import java.io.File
import java.io.IOException

/** Đưa ảnh app vừa dựng vào thư viện ảnh của máy, ở album BlitzBlitz. */
object Pictures {
  /** Android 9 trở xuống đòi quyền ghi cả bộ nhớ chung chỉ để làm việc này, nên ở đó không lưu. */
  val able: Boolean get() = Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q

  /** Trùng tên thì Android tự thêm số, không đè lên ảnh cũ. */
  fun save(context: Context, from: File, name: String) {
    val store = context.contentResolver
    val about = ContentValues().apply {
      put(MediaStore.MediaColumns.DISPLAY_NAME, name)
      put(MediaStore.MediaColumns.MIME_TYPE, "image/png")
      put(MediaStore.MediaColumns.RELATIVE_PATH, "${Environment.DIRECTORY_PICTURES}/BlitzBlitz")
      put(MediaStore.MediaColumns.IS_PENDING, 1)
    }
    val place = store.insert(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, about) ?: throw IOException("MediaStore")
    try {
      val out = store.openOutputStream(place) ?: throw IOException("MediaStore")
      out.use { to -> from.inputStream().use { it.copyTo(to) } }
      // Tới đây app khác mới thấy ảnh, nên không ai mở phải ảnh dở dang.
      store.update(place, ContentValues().apply { put(MediaStore.MediaColumns.IS_PENDING, 0) }, null, null)
    } catch (e: Exception) {
      store.delete(place, null, null)
      throw e
    }
  }
}
