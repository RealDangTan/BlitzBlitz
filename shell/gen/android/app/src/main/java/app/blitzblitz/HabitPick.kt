package app.blitzblitz

import android.appwidget.AppWidgetManager
import android.content.Intent
import android.os.Bundle
import androidx.appcompat.app.AppCompatActivity
import com.google.android.material.dialog.MaterialAlertDialogBuilder
import org.json.JSONArray
import org.json.JSONObject

/** Chọn habit cho widget Một habit. Launcher mở nó lúc đặt widget, và khi người dùng bấm sửa widget. */
class HabitPick : AppCompatActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    val id = intent.getIntExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, AppWidgetManager.INVALID_APPWIDGET_ID)
    val result = Intent().putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, id)
    setResult(RESULT_CANCELED, result)
    // App khác cũng mở được màn này, nên chỉ nhận đúng widget của mình.
    if (AppWidgetManager.getInstance(this).getAppWidgetInfo(id)?.provider?.className != HabitWidget::class.java.name) {
      finish()
      return
    }
    Widgets.habits(this) { habits ->
      runOnUiThread {
        when {
          isFinishing || isDestroyed -> {}
          // Chưa có habit nào để chọn: vẫn đặt widget, nó sẽ lấy habit đầu tiên được thêm.
          habits.isEmpty() -> {
            setResult(RESULT_OK, result)
            finish()
          }
          else -> MaterialAlertDialogBuilder(this)
            .setTitle(R.string.widget_habit_pick)
            .setItems(habits.map { it.second }.toTypedArray()) { _, n ->
              Widgets.work(this, JSONObject().put("choose", JSONArray().put(id).put(habits[n].first)))
              setResult(RESULT_OK, result)
              finish()
            }
            .setOnCancelListener { finish() }
            .show()
        }
      }
    }
  }
}
