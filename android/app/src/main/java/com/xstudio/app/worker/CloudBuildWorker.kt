package com.xstudio.app.worker

import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import androidx.core.app.NotificationCompat
import androidx.work.CoroutineWorker
import androidx.work.WorkerParameters
import com.xstudio.app.MainActivity
import com.xstudio.app.core.BuildRecord
import com.xstudio.app.data.AppLogger
import com.xstudio.app.data.BlueprintStore
import com.xstudio.app.data.SecurePrefs
import com.xstudio.app.github.GitHubClient
import kotlinx.coroutines.delay
import java.io.File

class CloudBuildWorker(
    appContext: Context,
    params: WorkerParameters,
) : CoroutineWorker(appContext, params) {

    override suspend fun doWork(): Result {
        val buildId = inputData.getString("build_id") ?: return Result.failure()
        val repoFullName = inputData.getString("repo") ?: return Result.failure()
        val siteName = inputData.getString("site_name") ?: "Extension"
        val packageId = inputData.getString("package_id").orEmpty()
        val slug = inputData.getString("slug").orEmpty()

        val prefs = SecurePrefs(applicationContext)
        val store = BlueprintStore(applicationContext)
        val token = prefs.githubToken ?: return Result.failure()
        val gh = GitHubClient()

        ensureChannel()
        var record = BuildRecord(
            id = buildId,
            siteName = siteName,
            packageId = packageId,
            targetFormat = "apk",
            status = "in_progress",
            createdAtMs = System.currentTimeMillis(),
            message = "Waiting for GitHub Actions runner...",
        )
        store.upsertBuild(record)

        // Poll up to ~10 minutes (40 * 15s)
        for (attempt in 1..40) {
            delay(15_000)
            val run = runCatching { gh.getLatestWorkflowRun(token, repoFullName) }.getOrNull() ?: continue
            val (runId, status, conclusion) = run
            record = record.copy(
                runId = runId,
                runUrl = "https://github.com/$repoFullName/actions/runs/$runId",
                status = if (status == "completed") conclusion.ifBlank { "failed" } else status,
                message = if (status == "completed") "Build $conclusion" else "Cloud build $status (check $attempt)...",
            )
            store.upsertBuild(record)

            if (status == "completed") {
                if (conclusion == "success") {
                    val assetUrl = runCatching { gh.findLatestReleaseApkUrl(token, repoFullName, slug) }.getOrNull()
                    val localApk = if (assetUrl != null) {
                        val dest = File(applicationContext.cacheDir, "apks/${slug.ifBlank { "extension" }}.apk")
                        runCatching { gh.downloadFile(token, assetUrl, dest) }.getOrNull()
                    } else null

                    store.upsertBuild(
                        record.copy(
                            status = "success",
                            artifactUrl = assetUrl,
                            localPath = localApk?.absolutePath,
                            message = if (localApk != null) "APK ready to install!" else "Build passed on GitHub Releases.",
                        ),
                    )
                    AppLogger.info("CloudBuild", "$siteName APK ready (${localApk?.name ?: "release"})")
                    notifyUser("$siteName APK Ready", "Tap to open XStudio and install.", buildId.hashCode())
                    return Result.success()
                } else {
                    AppLogger.error("CloudBuild", "$siteName failed: $conclusion")
                    notifyUser("$siteName Build Failed", "Tap to inspect logs in XStudio.", buildId.hashCode())
                    return Result.failure()
                }
            }
        }

        store.upsertBuild(record.copy(status = "failed", message = "Timed out waiting for GitHub Actions."))
        return Result.retry()
    }

    private fun ensureChannel() {
        val nm = applicationContext.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        val ch = NotificationChannel(CHANNEL_ID, "XStudio Cloud Builds", NotificationManager.IMPORTANCE_DEFAULT)
        nm.createNotificationChannel(ch)
    }

    private fun notifyUser(title: String, text: String, id: Int) {
        val nm = applicationContext.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        val intent = Intent(applicationContext, MainActivity::class.java).apply {
            flags = Intent.FLAG_ACTIVITY_SINGLE_TOP
        }
        val pi = PendingIntent.getActivity(
            applicationContext,
            id,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
        val n = NotificationCompat.Builder(applicationContext, CHANNEL_ID)
            .setSmallIcon(android.R.drawable.stat_sys_download_done)
            .setContentTitle(title)
            .setContentText(text)
            .setContentIntent(pi)
            .setAutoCancel(true)
            .build()
        runCatching { nm.notify(id, n) }
    }

    companion object {
        private const val CHANNEL_ID = "xstudio_builds"
    }
}
