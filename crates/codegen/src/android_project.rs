use crate::error::CodegenError;
use crate::kotlin::generate_kotlin_extension;
use aniyomi_blueprint::{Blueprint, MediaType, TargetFormat};
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct GeneratedAndroidProject {
    pub files: BTreeMap<String, String>,
    pub package_name: String,
    pub class_name: String,
}

pub fn generate_android_project(
    bp: &Blueprint,
    target: TargetFormat,
    compile_sdk: u32,
) -> Result<GeneratedAndroidProject, CodegenError> {
    let kt = generate_kotlin_extension(bp, target)?;
    let mut files = BTreeMap::new();

    let pkg_path = kt.package_name.replace('.', "/");
    let ext_lib_version = match target {
        TargetFormat::AniyomiApk if bp.meta.media_type == MediaType::Anime => "14",
        _ => "1.4",
    };
    let version_name = format!("{ext_lib_version}.{}", bp.meta.version_code);
    let (uses_feature, meta_class_key, meta_nsfw_key, extra_meta) = match (bp.meta.media_type, target)
    {
        (MediaType::Anime, TargetFormat::AniyomiApk) => (
            "tachiyomi.animeextension",
            "tachiyomi.animeextension.class",
            "tachiyomi.animeextension.nsfw",
            String::new(),
        ),
        (MediaType::Novel, TargetFormat::TsundokuNovelApk) => (
            "tachiyomi.novelextension",
            "tachiyomi.extension.class",
            "tachiyomi.extension.nsfw",
            "\n        <meta-data android:name=\"tachiyomi.novelextension\" android:value=\"true\" />"
                .to_string(),
        ),
        _ => (
            "tachiyomi.extension",
            "tachiyomi.extension.class",
            "tachiyomi.extension.nsfw",
            String::new(),
        ),
    };

    let nsfw_val = if bp.meta.nsfw { "1" } else { "0" };
    let app_label = escape_xml(&format!("XStudio: {}", bp.meta.name));

    files.insert(
        "settings.gradle.kts".into(),
        r#"pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}
dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories {
        google()
        mavenCentral()
    }
}
rootProject.name = "XStudioExtension"
include(":app", ":stubs")
"#
        .into(),
    );

    files.insert(
        "build.gradle.kts".into(),
        r#"plugins {
    id("com.android.application") version "8.5.2" apply false
    id("org.jetbrains.kotlin.android") version "1.9.25" apply false
    id("org.jetbrains.kotlin.jvm") version "1.9.25" apply false
}
"#
        .into(),
    );

    files.insert(
        "gradle.properties".into(),
        format!(
            "org.gradle.jvmargs=-Xmx1024m -XX:MaxMetaspaceSize=384m -XX:+UseSerialGC -Dfile.encoding=UTF-8\norg.gradle.workers.max=2\norg.gradle.caching=true\norg.gradle.parallel=true\nandroid.useAndroidX=true\nandroid.nonTransitiveRClass=true\nandroid.suppressUnsupportedCompileSdk={compile_sdk}\n"
        ),
    );

    files.insert(
        "app/build.gradle.kts".into(),
        format!(
            r#"plugins {{
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}}

android {{
    namespace = "{pkg}"
    compileSdk = {compile_sdk}

    defaultConfig {{
        applicationId = "{pkg}"
        minSdk = 21
        targetSdk = {compile_sdk}
        versionCode = {version_code}
        versionName = "{version_name}"
    }}

    buildTypes {{
        release {{
            isMinifyEnabled = false
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
        }}
    }}

    compileOptions {{
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }}
    kotlinOptions {{
        jvmTarget = "17"
    }}
}}

dependencies {{
    compileOnly(project(":stubs"))
}}
"#,
            pkg = kt.package_name,
            compile_sdk = compile_sdk,
            version_code = bp.meta.version_code,
            version_name = version_name,
        ),
    );

    files.insert(
        "app/proguard-rules.pro".into(),
        format!("-keep class {}.{} {{ *; }}\n", kt.package_name, kt.class_name),
    );

    files.insert(
        "app/src/main/AndroidManifest.xml".into(),
        format!(
            r#"<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android">
    <uses-feature android:name="{uses_feature}" />

    <application
        android:allowBackup="false"
        android:icon="@mipmap/ic_launcher"
        android:label="{app_label}">
        <meta-data
            android:name="{meta_class_key}"
            android:value=".{class_name}" />
        <meta-data
            android:name="{meta_nsfw_key}"
            android:value="{nsfw_val}" />{extra_meta}
    </application>
</manifest>
"#,
            uses_feature = uses_feature,
            app_label = app_label,
            meta_class_key = meta_class_key,
            class_name = kt.class_name,
            meta_nsfw_key = meta_nsfw_key,
            nsfw_val = nsfw_val,
            extra_meta = extra_meta,
        ),
    );

    files.insert(
        format!("app/src/main/kotlin/{pkg_path}/{}.kt", kt.class_name),
        kt.extension_kt,
    );
    files.insert(
        format!("app/src/main/kotlin/{pkg_path}/BlueprintRuntime.kt"),
        kt.runtime_kt,
    );

    // Offline compileOnly :stubs module matching Aniyomi, Mihon, OkHttp, Jsoup, RxJava contracts
    files.insert(
        "stubs/build.gradle.kts".into(),
        r#"plugins {
    id("org.jetbrains.kotlin.jvm")
}

java {
    sourceCompatibility = JavaVersion.VERSION_17
    targetCompatibility = JavaVersion.VERSION_17
}

tasks.withType<org.jetbrains.kotlin.gradle.tasks.KotlinCompile>().configureEach {
    kotlinOptions {
        jvmTarget = "17"
    }
}
"#
        .into(),
    );

    insert_stub_files(&mut files);

    Ok(GeneratedAndroidProject {
        files,
        package_name: kt.package_name,
        class_name: kt.class_name,
    })
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn insert_stub_files(files: &mut BTreeMap<String, String>) {
    files.insert(
        "stubs/src/main/kotlin/android/util/Base64.kt".into(),
        r#"@file:Suppress("unused", "UNUSED_PARAMETER")
package android.util

object Base64 {
    const val DEFAULT: Int = 0
    @JvmStatic fun decode(str: String, flags: Int): ByteArray = ByteArray(0)
}
"#
        .into(),
    );

    files.insert(
        "stubs/src/main/kotlin/rx/Observable.kt".into(),
        r#"@file:Suppress("unused", "UNUSED_PARAMETER")
package rx

import java.util.concurrent.Callable

class Observable<T> {
    companion object {
        @JvmStatic fun <T> fromCallable(func: Callable<T>): Observable<T> = Observable()
    }
}
"#
        .into(),
    );

    files.insert(
        "stubs/src/main/kotlin/okhttp3/OkHttpStubs.kt".into(),
        r#"@file:Suppress("unused", "UNUSED_PARAMETER")
package okhttp3

import java.io.Closeable

class OkHttpClient {
    fun newCall(request: Request): Call = throw NotImplementedError()
}

interface Call {
    fun execute(): Response
}

class Request {
    class Builder {
        fun url(url: String): Builder = this
        fun headers(headers: Headers): Builder = this
        fun header(name: String, value: String): Builder = this
        fun get(): Builder = this
        fun post(body: RequestBody): Builder = this
        fun put(body: RequestBody): Builder = this
        fun delete(): Builder = this
        fun delete(body: RequestBody): Builder = this
        fun build(): Request = Request()
    }
}

class Response : Closeable {
    val isSuccessful: Boolean = false
    val code: Int = 200
    val body: ResponseBody? = null
    override fun close() {}
}

abstract class ResponseBody : Closeable {
    abstract fun string(): String
    override fun close() {}
}

class Headers {
    class Builder {
        operator fun set(name: String, value: String): Builder = this
        fun build(): Headers = Headers()
    }
}

class MediaType {
    companion object {
        fun String.toMediaTypeOrNull(): MediaType? = null
    }
}

abstract class RequestBody {
    companion object {
        fun ByteArray.toRequestBody(contentType: MediaType? = null): RequestBody =
            object : RequestBody() {}
        fun String.toRequestBody(contentType: MediaType? = null): RequestBody =
            object : RequestBody() {}
    }
}

class FormBody : RequestBody() {
    class Builder {
        fun add(name: String, value: String): Builder = this
        fun build(): FormBody = FormBody()
    }
}

class MultipartBody : RequestBody() {
    companion object {
        val FORM: MediaType = MediaType()
    }
    class Builder {
        fun setType(type: MediaType): Builder = this
        fun addFormDataPart(name: String, value: String): Builder = this
        fun addFormDataPart(name: String, filename: String?, body: RequestBody): Builder = this
        fun build(): MultipartBody = MultipartBody()
    }
}

class HttpUrl {
    fun newBuilder(): Builder = Builder()
    class Builder {
        fun addQueryParameter(name: String, value: String?): Builder = this
        fun build(): HttpUrl = HttpUrl()
    }
    companion object {
        fun String.toHttpUrlOrNull(): HttpUrl? = null
    }
}
"#
        .into(),
    );

    files.insert(
        "stubs/src/main/kotlin/org/jsoup/JsoupStubs.kt".into(),
        r#"@file:Suppress("unused", "UNUSED_PARAMETER")
package org.jsoup

import org.jsoup.nodes.Document

object Jsoup {
    @JvmStatic fun parse(html: String): Document = Document()
    @JvmStatic fun parse(html: String, baseUri: String): Document = Document()
    @JvmStatic fun parseBodyFragment(bodyHtml: String, baseUri: String): Document = Document()
}
"#
        .into(),
    );

    files.insert(
        "stubs/src/main/kotlin/org/jsoup/nodes/Element.kt".into(),
        r#"@file:Suppress("unused", "UNUSED_PARAMETER")
package org.jsoup.nodes

import org.jsoup.select.Elements

open class Element {
    fun select(cssQuery: String): Elements = Elements()
    fun selectFirst(cssQuery: String): Element? = null
    fun text(): String = ""
    fun html(): String = ""
    fun outerHtml(): String = ""
    fun data(): String = ""
    fun attr(attributeKey: String): String = ""
    fun attr(attributeKey: String, attributeValue: String): Element = this
}

class Document : Element() {
    fun body(): Element = this
}
"#
        .into(),
    );

    files.insert(
        "stubs/src/main/kotlin/org/jsoup/select/Elements.kt".into(),
        r#"@file:Suppress("unused")
package org.jsoup.select

import org.jsoup.nodes.Element

class Elements : ArrayList<Element>() {
    fun remove(): Elements = this
}
"#
        .into(),
    );

    files.insert(
        "stubs/src/main/kotlin/eu/kanade/tachiyomi/animesource/AnimeSource.kt".into(),
        r#"@file:Suppress("unused")
package eu.kanade.tachiyomi.animesource

import eu.kanade.tachiyomi.animesource.model.AnimeFilterList
import eu.kanade.tachiyomi.animesource.model.AnimesPage
import rx.Observable

interface AnimeSource {
    val name: String
    val lang: String
}

interface AnimeCatalogueSource : AnimeSource {
    val supportsLatest: Boolean
    fun fetchPopularAnime(page: Int): Observable<AnimesPage>
    fun fetchLatestUpdates(page: Int): Observable<AnimesPage>
    fun fetchSearchAnime(page: Int, query: String, filters: AnimeFilterList): Observable<AnimesPage>
    fun getFilterList(): AnimeFilterList
}
"#
        .into(),
    );

    files.insert(
        "stubs/src/main/kotlin/eu/kanade/tachiyomi/animesource/online/AnimeHttpSource.kt".into(),
        r#"@file:Suppress("unused", "UNUSED_PARAMETER")
package eu.kanade.tachiyomi.animesource.online

import eu.kanade.tachiyomi.animesource.AnimeCatalogueSource
import eu.kanade.tachiyomi.animesource.model.*
import okhttp3.Headers
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.Response
import rx.Observable

abstract class AnimeHttpSource : AnimeCatalogueSource {
    abstract val baseUrl: String
    protected val client: OkHttpClient = OkHttpClient()
    protected open fun headersBuilder(): Headers.Builder = Headers.Builder()
    override fun fetchPopularAnime(page: Int): Observable<AnimesPage> = Observable.fromCallable { AnimesPage(emptyList(), false) }
    override fun fetchLatestUpdates(page: Int): Observable<AnimesPage> = Observable.fromCallable { AnimesPage(emptyList(), false) }
    override fun fetchSearchAnime(page: Int, query: String, filters: AnimeFilterList): Observable<AnimesPage> = Observable.fromCallable { AnimesPage(emptyList(), false) }
    open fun fetchAnimeDetails(anime: SAnime): Observable<SAnime> = Observable.fromCallable { anime }
    open fun fetchEpisodeList(anime: SAnime): Observable<List<SEpisode>> = Observable.fromCallable { emptyList() }
    open fun fetchVideoList(episode: SEpisode): Observable<List<Video>> = Observable.fromCallable { emptyList() }
    override fun getFilterList(): AnimeFilterList = AnimeFilterList()
    protected abstract fun popularAnimeRequest(page: Int): Request
    protected abstract fun popularAnimeParse(response: Response): AnimesPage
    protected abstract fun latestUpdatesRequest(page: Int): Request
    protected abstract fun latestUpdatesParse(response: Response): AnimesPage
    protected abstract fun searchAnimeRequest(page: Int, query: String, filters: AnimeFilterList): Request
    protected abstract fun searchAnimeParse(response: Response): AnimesPage
    protected abstract fun animeDetailsParse(response: Response): SAnime
    protected abstract fun episodeListParse(response: Response): List<SEpisode>
    protected abstract fun videoListParse(response: Response): List<Video>
}
"#
        .into(),
    );

    files.insert(
        "stubs/src/main/kotlin/eu/kanade/tachiyomi/animesource/model/AnimeModels.kt".into(),
        r#"@file:Suppress("unused")
package eu.kanade.tachiyomi.animesource.model

import okhttp3.Headers

class AnimesPage(val animes: List<SAnime>, val hasNextPage: Boolean)

class SAnime {
    var url: String = ""
    var title: String = ""
    var artist: String? = null
    var author: String? = null
    var description: String? = null
    var genre: String? = null
    var status: Int = 0
    var thumbnail_url: String? = null
    var initialized: Boolean = false
    companion object {
        const val UNKNOWN = 0
        const val ONGOING = 1
        const val COMPLETED = 2
        const val LICENSED = 3
        const val PUBLISHING_FINISHED = 4
        const val CANCELLED = 5
        const val ON_HIATUS = 6
        fun create(): SAnime = SAnime()
    }
}

class SEpisode {
    var url: String = ""
    var name: String = ""
    var date_upload: Long = 0L
    var episode_number: Float = -1f
    var scanlator: String? = null
    companion object {
        fun create(): SEpisode = SEpisode()
    }
}

data class Track(val url: String, val lang: String)

class Video(
    val url: String,
    val quality: String,
    val videoUrl: String?,
    val headers: Headers? = null,
    val subtitleTracks: List<Track> = emptyList(),
)

class AnimeFilterList(vararg filters: AnimeFilter<*>) : List<AnimeFilter<*>> by filters.toList()

sealed class AnimeFilter<T>(val name: String, var state: T) {
    class Header(name: String) : AnimeFilter<Any>(name, 0)
    class Separator(name: String = "") : AnimeFilter<Any>(name, 0)
    abstract class Select<V>(name: String, val values: Array<V>, state: Int = 0) : AnimeFilter<Int>(name, state)
    abstract class Text(name: String, state: String = "") : AnimeFilter<String>(name, state)
    abstract class CheckBox(name: String, state: Boolean = false) : AnimeFilter<Boolean>(name, state)
}
"#
        .into(),
    );

    files.insert(
        "stubs/src/main/kotlin/eu/kanade/tachiyomi/source/Source.kt".into(),
        r#"@file:Suppress("unused")
package eu.kanade.tachiyomi.source

import eu.kanade.tachiyomi.source.model.FilterList
import eu.kanade.tachiyomi.source.model.MangasPage
import rx.Observable

interface Source {
    val name: String
    val lang: String
}

interface CatalogueSource : Source {
    val supportsLatest: Boolean
    fun fetchPopularManga(page: Int): Observable<MangasPage>
    fun fetchLatestUpdates(page: Int): Observable<MangasPage>
    fun fetchSearchManga(page: Int, query: String, filters: FilterList): Observable<MangasPage>
    fun getFilterList(): FilterList
}
"#
        .into(),
    );

    files.insert(
        "stubs/src/main/kotlin/eu/kanade/tachiyomi/source/online/HttpSource.kt".into(),
        r#"@file:Suppress("unused", "UNUSED_PARAMETER")
package eu.kanade.tachiyomi.source.online

import eu.kanade.tachiyomi.source.CatalogueSource
import eu.kanade.tachiyomi.source.model.*
import okhttp3.Headers
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.Response
import rx.Observable

abstract class HttpSource : CatalogueSource {
    abstract val baseUrl: String
    protected val client: OkHttpClient = OkHttpClient()
    protected open fun headersBuilder(): Headers.Builder = Headers.Builder()
    override fun fetchPopularManga(page: Int): Observable<MangasPage> = Observable.fromCallable { MangasPage(emptyList(), false) }
    override fun fetchLatestUpdates(page: Int): Observable<MangasPage> = Observable.fromCallable { MangasPage(emptyList(), false) }
    override fun fetchSearchManga(page: Int, query: String, filters: FilterList): Observable<MangasPage> = Observable.fromCallable { MangasPage(emptyList(), false) }
    open fun fetchMangaDetails(manga: SManga): Observable<SManga> = Observable.fromCallable { manga }
    open fun fetchChapterList(manga: SManga): Observable<List<SChapter>> = Observable.fromCallable { emptyList() }
    open fun fetchPageList(chapter: SChapter): Observable<List<Page>> = Observable.fromCallable { emptyList() }
    override fun getFilterList(): FilterList = FilterList()
    protected abstract fun popularMangaRequest(page: Int): Request
    protected abstract fun popularMangaParse(response: Response): MangasPage
    protected abstract fun latestUpdatesRequest(page: Int): Request
    protected abstract fun latestUpdatesParse(response: Response): MangasPage
    protected abstract fun searchMangaRequest(page: Int, query: String, filters: FilterList): Request
    protected abstract fun searchMangaParse(response: Response): MangasPage
    protected abstract fun mangaDetailsParse(response: Response): SManga
    protected abstract fun chapterListParse(response: Response): List<SChapter>
    protected abstract fun pageListParse(response: Response): List<Page>
    protected abstract fun imageUrlParse(response: Response): String
}
"#
        .into(),
    );

    files.insert(
        "stubs/src/main/kotlin/eu/kanade/tachiyomi/source/model/MangaModels.kt".into(),
        r#"@file:Suppress("unused")
package eu.kanade.tachiyomi.source.model

class MangasPage(val mangas: List<SManga>, val hasNextPage: Boolean)

class SManga {
    var url: String = ""
    var title: String = ""
    var artist: String? = null
    var author: String? = null
    var description: String? = null
    var genre: String? = null
    var status: Int = 0
    var thumbnail_url: String? = null
    var initialized: Boolean = false
    companion object {
        const val UNKNOWN = 0
        const val ONGOING = 1
        const val COMPLETED = 2
        const val LICENSED = 3
        const val PUBLISHING_FINISHED = 4
        const val CANCELLED = 5
        const val ON_HIATUS = 6
        fun create(): SManga = SManga()
    }
}

class SChapter {
    var url: String = ""
    var name: String = ""
    var date_upload: Long = 0L
    var chapter_number: Float = -1f
    var scanlator: String? = null
    companion object {
        fun create(): SChapter = SChapter()
    }
}

class Page(val index: Int, val url: String = "", val imageUrl: String? = null)

class FilterList(vararg filters: Filter<*>) : List<Filter<*>> by filters.toList()

sealed class Filter<T>(val name: String, var state: T) {
    class Header(name: String) : Filter<Any>(name, 0)
    class Separator(name: String = "") : Filter<Any>(name, 0)
    abstract class Select<V>(name: String, val values: Array<V>, state: Int = 0) : Filter<Int>(name, state)
    abstract class Text(name: String, state: String = "") : Filter<String>(name, state)
    abstract class CheckBox(name: String, state: Boolean = false) : Filter<Boolean>(name, state)
}
"#
        .into(),
    );
}
