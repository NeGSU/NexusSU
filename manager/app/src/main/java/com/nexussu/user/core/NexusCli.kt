package com.nexussu.user.core

import android.content.Context
import java.io.BufferedReader
import java.io.File
import java.io.InputStreamReader
import java.util.concurrent.TimeUnit

/**
 * Jembatan ke daemon nexusd yang dibawa sebagai jniLibs/libnexusd.so (sistem
 * mengekstraknya otomatis dan bisa dieksekusi langsung lewat path di
 * applicationInfo.nativeLibraryDir), persis pola ksud di NeGSU.
 *
 * Tahap ini nexusd masih berjalan tanpa akses root: ia hanya membaca status
 * dari filesystem biasa (lihat kernel_iface.rs di sisi Rust), jadi semua
 * fungsi di sini aman dipanggil langsung tanpa su.
 */
object NexusCli {

    private fun daemonPath(context: Context): String =
        File(context.applicationInfo.nativeLibraryDir, "libnexusd.so").absolutePath

    private fun run(context: Context, vararg args: String): Result<String> = try {
        val process = ProcessBuilder(daemonPath(context), *args)
            .redirectErrorStream(true)
            .start()
        val output = BufferedReader(InputStreamReader(process.inputStream)).use { it.readText() }
        val finished = process.waitFor(5, TimeUnit.SECONDS)
        if (!finished) {
            process.destroyForcibly()
            Result.failure(IllegalStateException("nexusd tidak merespons"))
        } else {
            Result.success(output.trim())
        }
    } catch (e: Exception) {
        Result.failure(e)
    }

    /** Status kernel + jumlah modul, lihat format di daemon/src/status.rs */
    fun status(context: Context): Result<NexusStatus> =
        run(context, "status").map { NexusStatus.parse(it) }

    fun moduleList(context: Context): Result<List<String>> =
        run(context, "module", "list").map { out ->
            if (out.startsWith("(")) emptyList() else out.lines().filter { it.isNotBlank() }
        }

    fun removeModule(context: Context, id: String): Result<String> =
        run(context, "module", "remove", id)
}

data class NexusStatus(
    val active: Boolean,
    val isError: Boolean,
    val version: String,
    val detail: String,
) {
    companion object {
        fun parse(line: String): NexusStatus {
            val parts = line.split("|", limit = 3)
            val state = parts.getOrNull(0) ?: "inactive"
            val version = parts.getOrNull(1) ?: "-"
            val detail = parts.getOrNull(2) ?: ""
            return NexusStatus(
                active = state == "active",
                isError = state == "error",
                version = version,
                detail = detail,
            )
        }
    }
}
