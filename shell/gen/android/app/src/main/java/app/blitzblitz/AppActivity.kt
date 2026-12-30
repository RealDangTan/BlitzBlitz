package app.blitzblitz

import android.content.Intent
import android.graphics.Color
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.SystemBarStyle
import androidx.activity.addCallback
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.updatePadding

/**
 * Màn duy nhất của app. Màn hình chính không mở thẳng nó mà mở qua một trong các cửa có icon riêng trong
 * `AndroidManifest.xml`, xem [Icons].
 */
class AppActivity : TauriActivity() {
  /** Đang mở một màn của app khác để lấy kết quả về, như màn chọn ảnh. */
  private var asking = false
  private var page: WebView? = null
  /** Mép máy lúc này, dạng CSS. Trống khi chưa đo. Trang đọc nó từ một luồng khác. */
  @Volatile private var edges = ""

  override fun onCreate(savedInstanceState: Bundle?) {
    // Lúc mới mở thì theo máy. Trang nạp xong sẽ báo lại qua `BlitzBars`, vì người dùng có thể chọn khác máy.
    val bar = SystemBarStyle.auto(Color.TRANSPARENT, Color.TRANSPARENT)
    enableEdgeToEdge(bar, bar)
    Core.renew()
    // Mở lại từ danh sách app gần đây thì Android đưa lại đúng Intent cũ. Lần đó không phải một lần bấm widget.
    val again = savedInstanceState != null || intent.flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY != 0
    if (!again) go(intent)
    // Không còn gì để đóng thì Back đưa app xuống nền, như nút Home, để mở lại là có ngay. Android 12 trở lên tự làm vậy,
    // nhưng chỉ khi app được mở bằng icon, không phải từ widget hay thông báo.
    // Tauri cũng lùi trang khi Back, nhưng chỉ gắn vào màn đầu tiên của tiến trình (`AppPlugin`). Màn dựng lại sau khi vuốt
    // bỏ app phải tự lùi, để Back vẫn đóng thứ đang mở trong trang trước.
    onBackPressedDispatcher.addCallback(this) {
      val web = page
      if (web != null && web.canGoBack()) web.goBack() else moveTaskToBack(true)
    }
    super.onCreate(savedInstanceState)
  }

  override fun onNewIntent(intent: Intent) {
    super.onNewIntent(intent)
    go(intent)
  }

  @Suppress("OVERRIDE_DEPRECATION")
  override fun startActivityForResult(intent: Intent, requestCode: Int, options: Bundle?) {
    // Mở màn khác mà không đợi kết quả thì Android cũng đi qua đây, với mã âm.
    asking = requestCode >= 0
    @Suppress("DEPRECATION")
    super.startActivityForResult(intent, requestCode, options)
  }

  override fun onStart() {
    super.onStart()
    asking = false
  }

  /** Người dùng rời app, và có thể sắp nhìn thấy màn hình chính. */
  override fun onStop() {
    super.onStop()
    Widgets.refresh(this)
    // Đổi icon là đóng màn này, nên không đổi khi người dùng sắp quay lại với một tấm ảnh vừa chọn.
    if (!asking) Icons.apply(this)
  }

  override fun onDestroy() {
    Keep.closing(this)
    // Không còn màn nào để hiện hộp hỏi hay nhận câu trả lời.
    Updates.end("stopped")
    super.onDestroy()
    // Tiến trình còn sống sau màn này (`window::on_run`), nên trang cũ phải được tắt hẳn. Đợi một nhịp cho wry gỡ nó ra trước.
    page?.let { old -> Handler(Looper.getMainLooper()).post { old.destroy() } }
  }

  private fun go(intent: Intent) {
    intent.getStringExtra(Widgets.GO)?.let { Core.go(it) }
  }

  /**
   * Bàn phím mở ra thì thu trang lại phía trên nó. Phần tai thỏ, thanh trạng thái và vạch vuốt thì báo cho trang
   * bằng biến CSS: WebView cũ không điền `env(safe-area-inset-*)`.
   */
  override fun onWebViewCreate(webView: WebView) {
    super.onWebViewCreate(webView)
    page = webView
    // Chụm hai ngón là việc của mặt vẽ trong Board và Habit, không phải để phóng cả app như một bức ảnh.
    webView.settings.apply {
      setSupportZoom(false)
      builtInZoomControls = false
      displayZoomControls = false
    }
    webView.addJavascriptInterface(Bars(), "BlitzBars")
    val root = window.decorView.findViewById<android.view.View>(android.R.id.content)
    ViewCompat.setOnApplyWindowInsetsListener(root) { view, insets ->
      val bars = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout())
      val keys = insets.getInsets(WindowInsetsCompat.Type.ime())
      view.updatePadding(left = bars.left, right = bars.right, bottom = keys.bottom)
      val scale = resources.displayMetrics.density
      val bottom = if (keys.bottom > 0) 0f else bars.bottom / scale
      edges = ";--safe-top:${bars.top / scale}px;--safe-bottom:${bottom}px"
      webView.evaluateJavascript("document.documentElement.style.cssText += '$edges'", null)
      insets
    }
    ViewCompat.requestApplyInsets(root)
  }

  /** Phần `look.js` gọi tới. */
  inner class Bars {
    /** Gọi mỗi khi trang nạp. Trang tải lại, như lúc đổi ngôn ngữ, thì các biến đã báo cho trang cũ không còn. */
    @JavascriptInterface
    fun edges(): String = this@AppActivity.edges

    /** Gọi mỗi khi giao diện đổi sáng tối, để chữ trên thanh trạng thái vẫn đọc được. */
    @JavascriptInterface
    fun dark(on: Boolean) = runOnUiThread {
      WindowCompat.getInsetsController(window, window.decorView).apply {
        isAppearanceLightStatusBars = !on
        isAppearanceLightNavigationBars = !on
      }
    }
  }
}
