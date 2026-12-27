package app.blitzblitz

import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInstaller
import android.net.ConnectivityManager
import android.net.Uri
import android.os.Build
import android.provider.Settings
import androidx.core.content.IntentCompat
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.PluginManager
import java.io.File
import java.util.concurrent.atomic.AtomicReference
import kotlin.concurrent.thread

/**
 * Cài bản mới của chính app, từ file mà `update.rs` đã tải và soát chữ ký. Android cũng tự soát: APK không cùng khóa ký với bản
 * đang chạy thì nó không nhận.
 *
 * Cài được thì Android tắt app ngay, nên Rust chỉ nhận câu trả lời khi chưa cài được, xem `phone::install`.
 */
object Updates {
  /** Lần cài mà Rust đang đợi. Mỗi lần chỉ trả lời một lần. */
  private val waiting = AtomicReference<Invoke?>()

  fun metered(context: Context): Boolean =
    context.getSystemService(ConnectivityManager::class.java).isActiveNetworkMetered

  /** Từ Android 8, người dùng phải cho từng app quyền cài ứng dụng. */
  fun allowed(context: Context): Boolean =
    Build.VERSION.SDK_INT < Build.VERSION_CODES.O || context.packageManager.canRequestPackageInstalls()

  fun permission(context: Context) =
    Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:${context.packageName}"))

  fun begin(invoke: Invoke) {
    end("stopped")
    waiting.set(invoke)
  }

  /** `stopped`: người dùng bỏ ngang. `denied`: chưa có quyền. `failed`: Android không cài được, vì [why]. */
  fun end(how: String, why: String? = null) {
    waiting.getAndSet(null)?.resolve(JSObject().put("end", how).put("why", why))
  }

  /** Chép file cho Android rồi nhờ cài. Câu trả lời tới [UpdateReceiver]. */
  fun install(context: Context) {
    val file = File(waiting.get()?.getArgs()?.getString("file") ?: return)
    thread {
      try {
        val installer = context.packageManager.packageInstaller
        // Lần trước bỏ dở thì bản chép của nó vẫn nằm trong máy.
        for (old in installer.mySessions) installer.abandonSession(old.sessionId)
        val params = PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL)
        params.setAppPackageName(context.packageName)
        params.setSize(file.length())
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
          params.setRequireUserAction(PackageInstaller.SessionParams.USER_ACTION_NOT_REQUIRED)
        }
        val id = installer.createSession(params)
        installer.openSession(id).use { session ->
          session.openWrite("BlitzBlitz.apk", 0, file.length()).use { out ->
            file.inputStream().use { it.copyTo(out) }
            session.fsync(out)
          }
          // Android điền kết quả vào Intent này, nên nó phải sửa được.
          val mutable = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) PendingIntent.FLAG_MUTABLE else 0
          val answer = Intent(context, UpdateReceiver::class.java)
          val flags = PendingIntent.FLAG_UPDATE_CURRENT or mutable
          session.commit(PendingIntent.getBroadcast(context, id, answer, flags).intentSender)
        }
      } catch (e: Exception) {
        end("failed", e.message)
      }
    }
  }
}

/** Android trả lời một lần cài của [Updates]. */
class UpdateReceiver : BroadcastReceiver() {
  override fun onReceive(context: Context, intent: Intent) {
    when (intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)) {
      PackageInstaller.STATUS_PENDING_USER_ACTION -> confirm(intent)
      PackageInstaller.STATUS_SUCCESS, PackageInstaller.STATUS_FAILURE_ABORTED -> Updates.end("stopped")
      else -> Updates.end("failed", intent.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE))
    }
  }

  /** Android muốn người dùng bấm "Cài đặt" trên hộp của nó. */
  private fun confirm(answer: Intent) {
    val ask = IntentCompat.getParcelableExtra(answer, Intent.EXTRA_INTENT, Intent::class.java)
    val screen = PluginManager.activity
    if (ask == null || screen == null) return Updates.end("stopped")
    try {
      // Mã không âm để `AppActivity` biết người dùng sắp quay lại, và không đổi icon app giữa chừng.
      @Suppress("DEPRECATION")
      screen.startActivityForResult(ask, 1)
    } catch (e: RuntimeException) {
      Updates.end("failed", e.message)
    }
  }
}
