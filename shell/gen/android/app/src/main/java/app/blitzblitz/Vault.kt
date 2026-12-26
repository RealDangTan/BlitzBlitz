package app.blitzblitz

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import android.util.Log
import java.security.GeneralSecurityException
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/**
 * Khóa API, cho `vault.rs`. Khóa được mã hóa bằng một chìa nằm trong Android Keystore, là chìa mà không app nào lấy ra
 * được, kể cả app này. Bản đã mã hóa nằm trong vùng riêng của app, không vào bản sao lưu.
 */
object Vault {
  private const val STORE = "AndroidKeyStore"
  private const val ALIAS = "vault"
  private const val WAY = "AES/GCM/NoPadding"

  /** `null` là chưa cất, hoặc Android đã bỏ chìa cũ nên phải nhập lại khóa. */
  @Synchronized
  fun get(context: Context, name: String): String? {
    val kept = prefs(context).getString(name, null) ?: return null
    return try {
      val (iv, body) = kept.split('.').map { Base64.decode(it, Base64.NO_WRAP) }
      val cipher = Cipher.getInstance(WAY)
      cipher.init(Cipher.DECRYPT_MODE, key(), GCMParameterSpec(128, iv))
      // Tên đi kèm lúc mã hóa, nên bản mã của máy chủ này không đọc ra được dưới tên máy chủ khác.
      cipher.updateAAD(name.toByteArray())
      String(cipher.doFinal(body))
    } catch (e: GeneralSecurityException) {
      Log.w("BlitzVault", e)
      null
    }
  }

  /** Trống là bỏ khóa đang có. */
  @Synchronized
  fun set(context: Context, name: String, secret: String) {
    val edit = prefs(context).edit()
    if (secret.isEmpty()) {
      edit.remove(name)
    } else {
      val cipher = Cipher.getInstance(WAY)
      cipher.init(Cipher.ENCRYPT_MODE, key())
      cipher.updateAAD(name.toByteArray())
      val body = cipher.doFinal(secret.toByteArray())
      edit.putString(name, listOf(cipher.iv, body).joinToString(".") { Base64.encodeToString(it, Base64.NO_WRAP) })
    }
    check(edit.commit()) { "không ghi được" }
  }

  private fun prefs(context: Context) = context.getSharedPreferences("vault", Context.MODE_PRIVATE)

  private fun key(): SecretKey {
    val store = KeyStore.getInstance(STORE).apply { load(null) }
    (store.getKey(ALIAS, null) as? SecretKey)?.let { return it }
    val use = KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT
    val spec = KeyGenParameterSpec.Builder(ALIAS, use)
      .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
      .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
      .setKeySize(256)
      .build()
    return KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, STORE).run {
      init(spec)
      generateKey()
    }
  }
}
