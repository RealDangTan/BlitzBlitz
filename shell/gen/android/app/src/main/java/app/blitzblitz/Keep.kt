package app.blitzblitz

import android.annotation.SuppressLint
import android.app.AlarmManager
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.ServiceInfo
import android.net.ConnectivityManager
import android.net.Network
import android.os.Build
import android.os.IBinder
import android.util.Log
import androidx.core.app.NotificationCompat
import androidx.core.content.ContextCompat
import kotlin.concurrent.thread

/**
 * Giữ máy này nối với các máy khác khi app đã đóng: xong việc ở máy tính thì thông báo ở đây cũng đi, việc mới thêm ở đó
 * thì ở đây cũng nhắc. Phần nối và dữ liệu nằm ở `shell/src/night.rs`; ở đây chỉ giữ cho Android đừng tắt tiến trình, và
 * xem lại thông báo với widget mỗi khi có gì đổi. Android bắt phải có một thông báo thường trực, nên có một cái không kêu.
 *
 * Bật hay tắt là do Rust nói (`Reply::keep`): máy đã ghép, và công tắc trong Cài đặt đang bật.
 */
class Keep : Service() {
  @Volatile private var alive = false

  /** Vừa có mạng, hoặc vừa sáng màn hình: kết nối cũ có thể đã chết trong lúc máy ngủ. */
  private val network = object : ConnectivityManager.NetworkCallback() {
    override fun onAvailable(network: Network) = retry()
  }
  private val lit = object : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) = retry()
  }

  override fun onBind(intent: Intent?): IBinder? = null

  override fun onCreate() {
    super.onCreate()
    running = this
  }

  override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
    if (!show()) {
      // Android vừa tự dựng lại dịch vụ mà không cho nó chạy tiếp. Từ một giờ hẹn thì được phép.
      again(this)
      stopSelf()
      return START_NOT_STICKY
    }
    if (!alive) {
      alive = true
      getSystemService(ConnectivityManager::class.java).registerDefaultNetworkCallback(network)
      ContextCompat.registerReceiver(this, lit, IntentFilter(Intent.ACTION_SCREEN_ON), ContextCompat.RECEIVER_NOT_EXPORTED)
      thread(name = "keep") { hold() }
    }
    return START_STICKY
  }

  override fun onDestroy() {
    running = null
    if (alive) {
      alive = false
      getSystemService(ConnectivityManager::class.java).unregisterNetworkCallback(network)
      unregisterReceiver(lit)
      Core.stir()
    }
    super.onDestroy()
  }

  private fun hold() {
    try {
      var seen = Core.await(-1)
      while (alive && Core.keep(dataDir.absolutePath)) {
        val now = Core.await(seen)
        if (alive && now != seen) Widgets.refresh(this)
        seen = now
      }
    } finally {
      Core.rest()
      if (alive) stopSelf()
    }
  }

  /** Không làm trên luồng giao diện: bên Rust có thể đang bận giữ dữ liệu. */
  private fun retry() {
    thread { Core.retry() }
  }

  @SuppressLint("InlinedApi")
  private fun show(): Boolean {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
      // Thấp chứ không phải thấp nhất: thấp nhất thì Android tự hiện thêm một thông báo khác.
      val channel = NotificationChannel(CHANNEL, getString(R.string.keep), NotificationManager.IMPORTANCE_LOW)
      channel.setShowBadge(false)
      getSystemService(NotificationManager::class.java).createNotificationChannel(channel)
    }
    val open = PendingIntent.getActivity(this, 0, Widgets.open(this, null), PendingIntent.FLAG_IMMUTABLE)
    val card = NotificationCompat.Builder(this, CHANNEL)
      .setSmallIcon(R.drawable.ic_bell)
      .setContentTitle(getString(R.string.keep))
      .setContentText(getString(R.string.keep_about))
      .setStyle(NotificationCompat.BigTextStyle().bigText(getString(R.string.keep_about)))
      .setPriority(NotificationCompat.PRIORITY_LOW)
      .setSilent(true)
      .setShowWhen(false)
      .setOngoing(true)
      .setContentIntent(open)
      .build()
    return try {
      if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
        startForeground(ID, card, ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE)
      } else {
        startForeground(ID, card)
      }
      true
    } catch (e: RuntimeException) {
      Log.w(LOG, e)
      false
    }
  }

  companion object {
    private const val CHANNEL = "keep"
    private const val ID = 1
    private const val LOG = "BlitzKeep"

    @Volatile private var running: Keep? = null

    /** Bật hoặc tắt theo lời Rust. Android chưa cho bật lúc này thì lần có việc sau sẽ thử lại. */
    fun set(context: Context, on: Boolean) {
      val now = running
      if (on == (now != null)) return
      if (now != null) return now.stopSelf()
      try {
        ContextCompat.startForegroundService(context, Intent(context, Keep::class.java))
      } catch (e: RuntimeException) {
        Log.w(LOG, e)
      }
    }

    /** App sắp đóng, và Tauri đóng cả tiến trình theo. Android thường tự dựng dịch vụ lại; có hãng thì không, nên hẹn thêm. */
    fun closing(context: Context) {
      if (running != null) again(context)
    }

    private fun again(context: Context) {
      val alarms = context.getSystemService(AlarmManager::class.java)
      val redraw = Intent(context, ZetWidget::class.java).setAction(Widgets.REDRAW)
      val then = PendingIntent.getBroadcast(context, 1, redraw, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
      val at = System.currentTimeMillis() + 5_000
      if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S || alarms.canScheduleExactAlarms()) {
        alarms.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, then)
      } else {
        alarms.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, then)
      }
    }
  }
}
