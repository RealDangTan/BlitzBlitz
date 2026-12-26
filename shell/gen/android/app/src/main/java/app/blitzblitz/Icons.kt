package app.blitzblitz

import android.content.ComponentName
import android.content.Context
import android.content.pm.ActivityInfo
import android.content.pm.PackageManager

/**
 * Icon của app ở màn hình chính. Android không cho đổi icon lúc app đang chạy, nên mỗi icon là một cửa vào app khai sẵn
 * trong `AndroidManifest.xml`, và đổi icon là bật cửa này, tắt cửa kia.
 */
object Icons {
  private const val WANT = "icon"

  private fun kept(context: Context) = context.getSharedPreferences("icons", Context.MODE_PRIVATE)

  /** Nhớ icon người dùng muốn, trống là icon gốc. [apply] đổi thật khi người dùng rời app. */
  fun want(context: Context, code: String) = kept(context).edit().putString(WANT, code).apply()

  fun apply(context: Context) {
    val code = kept(context).getString(WANT, null) ?: return
    val doors = doors(context)
    val home = AppActivity::class.java.name.substringBeforeLast('.')
    val named = { name: String -> doors.find { it.name == "$home.$name" } }
    val pick = named("icon.${code.replace('-', '_')}") ?: named("MainActivity") ?: return
    // Bật cửa mới trước, để không lúc nào app thiếu lối vào.
    if (!isOpen(context, pick)) set(context, pick, PackageManager.COMPONENT_ENABLED_STATE_ENABLED)
    for (door in doors) {
      if (door.name != pick.name && isOpen(context, door)) set(context, door, PackageManager.COMPONENT_ENABLED_STATE_DISABLED)
    }
  }

  /** Mọi cửa dẫn vào [AppActivity], kể cả cửa đang tắt. */
  private fun doors(context: Context): List<ActivityInfo> {
    val flags = PackageManager.GET_ACTIVITIES or PackageManager.MATCH_DISABLED_COMPONENTS
    val all = context.packageManager.getPackageInfo(context.packageName, flags).activities.orEmpty()
    return all.filter { it.targetActivity == AppActivity::class.java.name }
  }

  private fun isOpen(context: Context, door: ActivityInfo) =
    when (context.packageManager.getComponentEnabledSetting(ComponentName(context, door.name))) {
      PackageManager.COMPONENT_ENABLED_STATE_DEFAULT -> door.enabled
      PackageManager.COMPONENT_ENABLED_STATE_ENABLED -> true
      else -> false
    }

  private fun set(context: Context, door: ActivityInfo, state: Int) {
    context.packageManager.setComponentEnabledSetting(ComponentName(context, door.name), state, PackageManager.DONT_KILL_APP)
  }
}
