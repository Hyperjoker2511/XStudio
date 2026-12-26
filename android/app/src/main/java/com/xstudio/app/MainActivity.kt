package com.xstudio.app

import android.Manifest
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.activity.viewModels
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.List
import androidx.compose.material.icons.filled.Build
import androidx.compose.material.icons.filled.CloudDone
import androidx.compose.material.icons.filled.Language
import androidx.compose.material3.Icon
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationBarItemDefaults
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import com.xstudio.app.data.AppLogger
import com.xstudio.app.ui.browser.BrowserScreen
import com.xstudio.app.ui.builds.BuildsScreen
import com.xstudio.app.ui.sites.SitesScreen
import com.xstudio.app.ui.theme.StudioBlack
import com.xstudio.app.ui.theme.StudioMuted
import com.xstudio.app.ui.theme.StudioSurface
import com.xstudio.app.ui.theme.XStudioTheme
import com.xstudio.app.ui.wizard.WizardScreen

class MainActivity : ComponentActivity() {
    private val vm: MainViewModel by viewModels()

    private val notifPermLauncher = registerForActivityResult(
        ActivityResultContracts.RequestPermission(),
    ) { /* optional notification permission */ }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            notifPermLauncher.launch(Manifest.permission.POST_NOTIFICATIONS)
        }

        setContent {
            val dynamicColor by vm.prefs.dynamicColor.collectAsState(initial = false)
            val activeRepo by vm.prefs.repoFullName.collectAsState(initial = "")
            val keystoreReady by vm.prefs.keystoreReady.collectAsState(initial = false)
            val savedOauthClientId by vm.prefs.oauthClientId.collectAsState(initial = "")
            val activeTab by vm.activeTab.collectAsState()
            val sites by vm.sites.collectAsState()
            val builds by vm.builds.collectAsState()
            val logs by AppLogger.logs.collectAsState()
            val summary by vm.summary.collectAsState()
            val wizardStep by vm.wizardStep.collectAsState()
            val browserUrl by vm.browserUrl.collectAsState()
            val sampleUrl by vm.sampleUrl.collectAsState()
            val pickerField by vm.pickerField.collectAsState()
            val cookies by vm.cookies.collectAsState()
            val captured by vm.capturedRequests.collectAsState()
            val capturedApis by vm.capturedApis.collectAsState()
            val capturedStreamCount by vm.capturedStreamCount.collectAsState()
            val detection by vm.detectionReport.collectAsState()
            val health by vm.healthReport.collectAsState()
            val previewTitle by vm.stagePreviewTitle.collectAsState()
            val previewBody by vm.stagePreviewBody.collectAsState()
            val previewCards by vm.previewCards.collectAsState()
            val previewEmptyHint by vm.previewEmptyHint.collectAsState()
            val stageError by vm.stageError.collectAsState()
            val isBusy by vm.isBusy.collectAsState()
            val ghUser by vm.gitHubUser.collectAsState()
            val deviceCode by vm.deviceCodePrompt.collectAsState()
            val signInError by vm.signInError.collectAsState()

            XStudioTheme(useDynamicColor = dynamicColor) {
                Scaffold(
                    containerColor = StudioBlack,
                    bottomBar = {
                        NavigationBar(
                            containerColor = StudioSurface,
                            tonalElevation = 0.dp,
                        ) {
                            val tabs = listOf(
                                Triple("Sites", Icons.AutoMirrored.Filled.List, 0),
                                Triple("Build", Icons.Default.Build, 1),
                                Triple("Browser", Icons.Default.Language, 2),
                                Triple("Builds", Icons.Default.CloudDone, 3),
                            )
                            tabs.forEach { (label, icon, idx) ->
                                NavigationBarItem(
                                    selected = activeTab == idx,
                                    onClick = { vm.setTab(idx) },
                                    icon = { Icon(icon, contentDescription = label) },
                                    label = { Text(label) },
                                    colors = NavigationBarItemDefaults.colors(
                                        selectedIconColor = StudioBlack,
                                        selectedTextColor = Color.White,
                                        indicatorColor = Color.White,
                                        unselectedIconColor = StudioMuted,
                                        unselectedTextColor = StudioMuted,
                                    ),
                                )
                            }
                        }
                    },
                ) { padding ->
                    Box(Modifier.fillMaxSize().padding(padding)) {
                        when (activeTab) {
                            0 -> SitesScreen(
                                sites = sites,
                                activeSiteId = summary.packageId,
                                onSelectSite = { vm.selectSite(it) },
                                onCreateSite = { vm.createNewSite(it) },
                                onRollbackSite = { vm.rollbackSite(it) },
                                onDeleteSite = { vm.deleteSite(it) },
                            )
                            1 -> WizardScreen(
                                step = wizardStep,
                                summary = summary,
                                sampleUrl = sampleUrl,
                                detectionReport = detection,
                                healthReport = health,
                                capturedApis = capturedApis,
                                stagePreviewTitle = previewTitle,
                                stagePreviewBody = previewBody,
                                previewCards = previewCards,
                                previewEmptyHint = previewEmptyHint,
                                stageError = stageError,
                                isBusy = isBusy,
                                cookiesCount = cookies.size,
                                onStepChange = vm::setWizardStep,
                                onUpdateField = vm::updateField,
                                onToggleReverse = vm::toggleReverseEntries,
                                onSampleUrlChange = vm::setSampleUrl,
                                onOpenInBrowser = vm::openInBrowser,
                                onAutoDetect = vm::autoDetectCurrentUrl,
                                onApplyDetection = vm::applyDetection,
                                onSwitchMirror = vm::switchMirror,
                                onImportApi = vm::importCapturedRequest,
                                onResetSearchToGet = vm::resetSearchToGet,
                                onAutoFillStage = vm::autoFillStage,
                                onStartPick = vm::startPick,
                                onTestStage = vm::testStage,
                                onRunHealthCheck = vm::runHealthCheck,
                                onBuildAndShip = vm::buildAndShipApk,
                                onExportNovelJs = vm::exportNovelJs,
                            )
                            2 -> BrowserScreen(
                                currentUrl = browserUrl,
                                pickerField = pickerField,
                                capturedRequests = captured,
                                capturedApiCount = capturedApis.size,
                                capturedStreamCount = capturedStreamCount,
                                cookiesCount = cookies.size,
                                onUrlChange = vm::setBrowserUrl,
                                onCapturedRequest = vm::onCapturedRequest,
                                onElementPicked = vm::applyPickedElement,
                                onDomSnapshot = vm::onDomSnapshot,
                                onAutoBuild = vm::autoBuildFromBrowser,
                                onSyncCookies = vm::syncCookies,
                                onImportRequest = vm::importCapturedRequest,
                                onClearRequests = vm::clearRequests,
                                onStopPicker = vm::stopPick,
                                onStartQuickPick = {
                                    val field = when (wizardStep) {
                                        1, 2 -> "feeds.popular.card"
                                        3 -> "details.title"
                                        4 -> "entries.item"
                                        else -> when (summary.mediaType) {
                                            "manga" -> "manga.page"
                                            "novel" -> "novel.content"
                                            else -> "anime.server"
                                        }
                                    }
                                    vm.startPick(field)
                                },
                            )
                            3 -> BuildsScreen(
                                builds = builds,
                                logs = logs,
                                gitHubUser = ghUser,
                                activeRepo = activeRepo,
                                keystoreReady = keystoreReady,
                                dynamicColor = dynamicColor,
                                savedOauthClientId = savedOauthClientId,
                                deviceCodePrompt = deviceCode,
                                signInError = signInError,
                                isBusy = isBusy,
                                onStartDeviceLogin = vm::startDeviceLogin,
                                onSaveOauthClientId = vm::saveOauthClientId,
                                onSavePat = vm::saveGitHubToken,
                                onSignOut = vm::signOutGitHub,
                                onAutoSetupRepo = vm::autoSetupRepo,
                                onUploadSigningPassword = vm::uploadSigningPassword,
                                onInstallApk = vm::installApk,
                                onShareFile = vm::shareFile,
                                onToggleDynamicColor = vm::setDynamicColor,
                                onClearLogs = { AppLogger.clear() },
                            )
                        }
                    }
                }
            }
        }
    }
}
