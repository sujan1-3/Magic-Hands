package dev.magichands.preview

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import app.tauri.annotation.Command
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

@TauriPlugin
class VaultPlugin(private val host: Activity) : Plugin(host) {
    private val prefs = host.getSharedPreferences("magichands.credentials", Activity.MODE_PRIVATE)
    private val alias = "dev.magichands.preview.providers.v1"

    private fun key(): SecretKey {
        val store = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        val existing = store.getKey(alias, null)
        if (existing is SecretKey) return existing
        return KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore").apply {
            init(KeyGenParameterSpec.Builder(alias, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
                .setKeySize(256).setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE).build())
        }.generateKey()
    }

    @Command
    fun saveSecret(invoke: Invoke) {
        try {
            val args = invoke.getArgs()
            val slot = args.getString("slot")
            val value = args.getString("value")
            val editor = prefs.edit()
            if (value.isEmpty()) editor.remove(slot)
            else {
                val cipher = Cipher.getInstance("AES/GCM/NoPadding")
                cipher.init(Cipher.ENCRYPT_MODE, key())
                cipher.updateAAD(slot.toByteArray())
                check(cipher.iv.size == 12)
                val blob = cipher.iv + cipher.doFinal(value.toByteArray())
                editor.putString(slot, Base64.encodeToString(blob, Base64.NO_WRAP))
            }
            check(editor.commit())
            invoke.resolve(JSObject())
        } catch (_: Exception) { invoke.reject("Keystore unavailable") }
    }

    @Command
    fun loadSecret(invoke: Invoke) {
        try {
            val slot = invoke.getArgs().getString("slot")
            val stored = prefs.getString(slot, null)
            val value = if (stored == null) "" else {
                val blob = Base64.decode(stored, Base64.NO_WRAP)
                val cipher = Cipher.getInstance("AES/GCM/NoPadding")
                cipher.init(Cipher.DECRYPT_MODE, key(), GCMParameterSpec(128, blob, 0, 12))
                cipher.updateAAD(slot.toByteArray())
                String(cipher.doFinal(blob, 12, blob.size - 12), Charsets.UTF_8)
            }
            invoke.resolve(JSObject().apply { put("value", value) })
        } catch (_: Exception) { invoke.reject("Keystore unavailable") }
    }

    @Command
    fun authorize(invoke: Invoke) {
        try {
            val url = Uri.parse(invoke.getArgs().getString("url"))
            require(url.scheme == "https" && url.host == "auth.openai.com" && url.path == "/api/accounts/authorize")
            host.startActivity(Intent(Intent.ACTION_VIEW, url).addCategory(Intent.CATEGORY_BROWSABLE))
            invoke.resolve(JSObject())
        } catch (_: Exception) { invoke.reject("No system browser available") }
    }
}
