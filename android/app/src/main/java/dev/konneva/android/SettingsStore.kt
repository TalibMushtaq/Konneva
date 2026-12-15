package dev.konneva.android

import android.content.Context
import android.util.Base64
import java.security.KeyStore
import javax.crypto.Cipher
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
 * Small SharedPreferences wrapper. The shared campus password is deliberately
 * stored as plain text in private preferences so it does not depend on an
 * AndroidKeyStore key or a keyring unlock. Backups stay disabled in the manifest.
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
    private val plainKey = "password"
    private val legacyAlias = "konneva-password"
    private val legacyIvKey = "password.iv"
    private val legacyValueKey = "password.value"

    fun hasValue(): Boolean = prefs.contains(plainKey) || load() != null

    fun save(password: String) {
        prefs.edit()
            .putString(plainKey, password)
            .remove(legacyIvKey)
            .remove(legacyValueKey)
            .apply()
    }

    fun load(): String? {
        prefs.getString(plainKey, null)?.let { return it }

        // One-time migration from the old AndroidKeyStore-encrypted preference.
        val iv = prefs.getString(legacyIvKey, null) ?: return null
        val value = prefs.getString(legacyValueKey, null) ?: return null
        val decoded = decryptLegacy(iv, value)
        if (decoded == null) {
            prefs.edit().remove(legacyIvKey).remove(legacyValueKey).apply()
            return null
        }

        val stored = prefs.edit()
            .putString(plainKey, decoded)
            .remove(legacyIvKey)
            .remove(legacyValueKey)
            .commit()
        if (!stored || prefs.getString(plainKey, null) != decoded) return null
        runCatching {
            KeyStore.getInstance("AndroidKeyStore").apply { load(null) }.deleteEntry(legacyAlias)
        }
        return decoded
    }

    private fun decryptLegacy(iv: String, value: String): String? = try {
        val keyStore = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        val key = keyStore.getKey(legacyAlias, null) as? SecretKey
            ?: return null
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(
            Cipher.DECRYPT_MODE,
            key,
            GCMParameterSpec(128, Base64.decode(iv, Base64.NO_WRAP)),
        )
        cipher.doFinal(Base64.decode(value, Base64.NO_WRAP))
            .toString(Charsets.UTF_8)
    } catch (_: Exception) {
        // A reset/invalidated Keystore key must not crash monitoring.
        null
    }
}
