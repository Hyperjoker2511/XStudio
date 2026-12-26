package com.xstudio.app.core

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

@Serializable
data class CookieEntry(
    val url: String,
    val name: String,
    val value: String,
)

@Serializable
data class CapturedRequest(
    val id: String,
    val method: String,
    val url: String,
    val origin: String = "",
    val isCrossDomain: Boolean = false,
    val kind: String = "fetch",
    val status: Int = 0,
    val responsePreview: String? = null,
    val source: String = "js",
)

@Serializable
data class PickedElement(
    val targetField: String,
    val selector: String,
    val listSelector: String? = null,
    val matchCount: Int = 1,
    val sampleText: String = "",
    val sampleHref: String? = null,
    val sampleSrc: String? = null,
    val suggestedAttr: String = "text",
    val pageUrl: String = "",
)

@Serializable
data class SiteDetectionReport(
    val siteTitle: String = "",
    val lang: String = "en",
    val architecture: String = "Unknown",
    val templateFamily: String = "custom",
    val diagnosis: String = "ok",
    val httpStatus: Int = 0,
    val finalUrl: String = "",
    val redirectedHost: String? = null,
    val suggestedMediaType: String = "anime",
    val challengeDetected: Boolean = false,
    val hasNextData: Boolean = false,
    val matchedCardsCount: Int = 0,
    val popularSelector: String? = null,
    val titleSelector: String? = null,
    val urlSelector: String? = null,
    val coverSelector: String? = null,
    val nextPageSelector: String? = null,
    val nextPageUrlTemplate: String? = null,
    val searchUrlTemplate: String? = null,
    val detailsTitleSelector: String? = null,
    val detailsCoverSelector: String? = null,
    val detailsSynopsisSelector: String? = null,
    val detailsGenresSelector: String? = null,
    val detailsStatusSelector: String? = null,
    val entriesItemSelector: String? = null,
    val entriesNameSelector: String? = null,
    val entriesUrlSelector: String? = null,
    val entriesCount: Int = 0,
    val novelContentSelector: String? = null,
    val mangaPageSelector: String? = null,
    val animeServerSelector: String? = null,
    val animeServerAttr: String? = null,
    val scriptSelector: String? = null,
    val scriptItemsPath: String? = null,
    val scriptTitlePath: String? = null,
    val scriptUrlPath: String? = null,
    val scriptCoverPath: String? = null,
    val sampleItemUrl: String? = null,
    val hints: List<String> = emptyList(),
)

@Serializable
data class HealthStep(
    val step: String,
    val ok: Boolean,
    val durationMs: Long = 0,
    val summary: String = "",
    val warnings: List<String> = emptyList(),
    val error: String? = null,
)

@Serializable
data class HealthReport(
    val overallOk: Boolean = false,
    val steps: List<HealthStep> = emptyList(),
)

@Serializable
data class SavedSiteRecord(
    val id: String,
    val name: String,
    val mediaType: String,
    val baseUrl: String,
    val updatedAtMs: Long,
    val blueprintJson: String,
    val hasSnapshot: Boolean = false,
)

@Serializable
data class BuildRecord(
    val id: String,
    val siteName: String,
    val packageId: String,
    val targetFormat: String,
    val status: String, // queued, in_progress, success, failed, local_ready
    val createdAtMs: Long,
    val runId: Long? = null,
    val runUrl: String? = null,
    val artifactUrl: String? = null,
    val localPath: String? = null,
    val message: String = "",
)

@Serializable
data class GitHubUser(
    val login: String,
    @SerialName("avatar_url") val avatarUrl: String = "",
    val name: String? = null,
)

@Serializable
data class GitHubRepo(
    val name: String,
    @SerialName("full_name") val fullName: String,
    val private: Boolean = false,
    @SerialName("default_branch") val defaultBranch: String = "main",
    @SerialName("html_url") val htmlUrl: String = "",
)

@Serializable
data class GeneratedProject(
    val kind: String,
    val packageName: String = "",
    val filename: String = "",
    val content: String = "",
    val files: Map<String, String> = emptyMap(),
)

data class PreviewCard(
    val title: String,
    val subtitle: String = "",
    val url: String = "",
    val cover: String? = null,
)

