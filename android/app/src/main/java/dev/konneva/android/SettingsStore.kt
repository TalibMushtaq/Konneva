package dev.konneva.android

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

data class KonnevaSettings(
    val ssid: String = "",
    val portalHost: String = "192.168.150.1",
    val portalPort: Int = 8090,
    val username: String = "",
    val useGateway: Boolean = true,
    val monitoring: Boolean = false,
    val startOnBoot: Boolean = true,
    val sharePresence: Boolean = true,
)

/**
 * Small SharedPreferences wrapper. The password is encrypted with an
 * AndroidKeyStore AES/GCM key, so it is never written in plaintext.
 */
class SettingsStore(context: Context) {
    private val prefs = context.getSharedPreferences("konneva", Context.MODE_PRIVATE)
    private val passwordStore = PasswordStore(prefs)

    fun load(): KonnevaSettings = KonnevaSettings(
        ssid = prefs.getString("ssid", "") ?: "",
        portalHost = prefs.getString("portal_host", "192.168.150.1") ?: "192.168.150.1",
        portalPort = prefs.getInt("portal_port", 8090),
        username = prefs.getString("username", "") ?: "",
        useGateway = prefs.getBoolean("use_gateway", true),
        monitoring = prefs.getBoolean("monitoring", false),
        startOnBoot = prefs.getBoolean("start_on_boot", true),
        sharePresence = prefs.getBoolean("share_presence", true),
    )

    fun save(settings: KonnevaSettings, newPassword: String? = null) {
        prefs.edit()
            .putString("ssid", settings.ssid.trim())
            .putString("portal_host", settings.portalHost.trim())
            .putInt("portal_port", settings.portalPort)
            .putString("username", settings.username.trim())
            .putBoolean("use_gateway", settings.useGateway)
            .putBoolean("start_on_boot", settings.startOnBoot)
            .putBoolean("share_presence", settings.sharePresence)
            .apply()

        if (!newPassword.isNullOrEmpty()) {
            passwordStore.save(newPassword)
        }
    }

    fun setMonitoring(enabled: Boolean) {
        prefs.edit().putBoolean("monitoring", enabled).apply()
    }

    /** Random installation counter; never derived from hardware or accounts. */
    fun installId(): String {
        prefs.getString("install_id", null)?.takeIf { it.isNotBlank() }?.let { return it }
        val generated = java.util.UUID.randomUUID().toString().replace("-", "")
        prefs.edit().putString("install_id", generated).apply()
        return generated
    }

    fun password(): String? = passwordStore.load()

    fun hasPassword(): Boolean = passwordStore.hasValue()
}

private class PasswordStore(
    private val prefs: android.content.SharedPreferences,
) {
    private val alias = "konneva-password"
    private val ivKey = "password.iv"
    private val valueKey = "password.value"

    fun hasValue(): Boolean = prefs.contains(valueKey)

    fun save(password: String) {
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.ENCRYPT_MODE, key())
        val encrypted = cipher.doFinal(password.toByteArray(Charsets.UTF_8))
        prefs.edit()
            .putString(ivKey, Base64.encodeToString(cipher.iv, Base64.NO_WRAP))
            .putString(valueKey, Base64.encodeToString(encrypted, Base64.NO_WRAP))
            .apply()
    }

    fun load(): String? {
        val iv = prefs.getString(ivKey, null) ?: return null
        val value = prefs.getString(valueKey, null) ?: return null
        return try {
            val cipher = Cipher.getInstance("AES/GCM/NoPadding")
            cipher.init(
                Cipher.DECRYPT_MODE,
                key(),
                GCMParameterSpec(128, Base64.decode(iv, Base64.NO_WRAP)),
            )
            cipher.doFinal(Base64.decode(value, Base64.NO_WRAP))
                .toString(Charsets.UTF_8)
        } catch (_: Exception) {
            // A reset/invalidated Keystore key must not crash monitoring.
            prefs.edit().remove(ivKey).remove(valueKey).apply()
            null
        }
    }

    private fun key(): SecretKey {
        val keyStore = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        (keyStore.getKey(alias, null) as? SecretKey)?.let { return it }

        val generator = KeyGenerator.getInstance(
            KeyProperties.KEY_ALGORITHM_AES,
            "AndroidKeyStore",
        )
        generator.init(
            KeyGenParameterSpec.Builder(
                alias,
                KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT,
            )
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(256)
                .build(),
        )
        return generator.generateKey()
    }
}
