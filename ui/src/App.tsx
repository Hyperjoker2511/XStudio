import { useEffect, useRef, useState } from 'react';
import { TopBar } from './components/TopBar';
import { EasyWizard, type WizardStep } from './components/EasyWizard';
import { PowerPipeline } from './components/PowerPipeline';
import { BrowserPane } from './components/BrowserPane';
import { BottomDrawer, type DrawerTab } from './components/BottomDrawer';
import { DoctorModal } from './components/DoctorModal';
import { CommandPalette, type PaletteAction } from './components/CommandPalette';
import { SavedSitesModal, type SavedSiteEntry } from './components/SavedSitesModal';
import { createStarterBlueprint } from './lib/presets';
import { isTauriEnv, listenEvent, studioApi } from './lib/tauri';
import type {
  Blueprint,
  BuildResult,
  CapturedRequest,
  CookieEntry,
  FeedPage,
  HealthReport,
  MediaDetails,
  MediaEntry,
  PickedElement,
  RepoServerStatus,
  RepoStatus,
  SiteDetectionReport,
  ToolchainReport,
  VideoSource,
} from './types/blueprint';

const SAVED_SITES_KEY = 'xstudio.savedBlueprints.v1';

function loadSavedSites(): SavedSiteEntry[] {
  try {
    const raw = localStorage.getItem(SAVED_SITES_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw);
    return Array.isArray(parsed) ? parsed : [];
  } catch {
    return [];
  }
}

export function App() {
  const [savedSites, setSavedSites] = useState<SavedSiteEntry[]>(() => loadSavedSites());
  const [blueprint, setBlueprint] = useState<Blueprint>(() => {
    const existing = loadSavedSites();
    return existing[0]?.blueprint ?? createStarterBlueprint('anime');
  });
  const [mode, setMode] = useState<'easy' | 'power'>('easy');
  const [wizardStep, setWizardStep] = useState<WizardStep>(1);
  const [lowRamMode, setLowRamMode] = useState(true);

  const [browserActive, setBrowserActive] = useState(false);
  const [browserUrl, setBrowserUrl] = useState(() => blueprint.meta.baseUrl || 'https://anime.example.com');
  const [navigateRequest, setNavigateRequest] = useState<{ url: string; seq: number } | null>(null);
  const [pickerField, setPickerField] = useState<string | null>(null);
  const [cookies, setCookies] = useState<CookieEntry[]>([]);
  const [isSyncingCookies, setIsSyncingCookies] = useState(false);

  const [drawerOpen, setDrawerOpen] = useState(false);
  const [drawerTab, setDrawerTab] = useState<DrawerTab>('preview');
  const [capturedRequests, setCapturedRequests] = useState<CapturedRequest[]>([]);

  const [isTesting, setIsTesting] = useState(false);
  const [stageError, setStageError] = useState<string | null>(null);
  const [healthReport, setHealthReport] = useState<HealthReport | null>(null);
  const [previewFeed, setPreviewFeed] = useState<FeedPage | null>(null);
  const [previewDetails, setPreviewDetails] = useState<MediaDetails | null>(null);
  const [previewEntries, setPreviewEntries] = useState<MediaEntry[] | null>(null);
  const [previewVideos, setPreviewVideos] = useState<{
    servers: Array<{ name: string; url: string }>;
    videos: VideoSource[];
  } | null>(null);
  const [previewPages, setPreviewPages] = useState<Array<{ index: number; imageUrl: string }> | null>(
    null,
  );
  const [previewNovel, setPreviewNovel] = useState<{ html: string; text: string } | null>(null);

  const [toolchain, setToolchain] = useState<ToolchainReport | null>(null);
  const [doctorOpen, setDoctorOpen] = useState(false);
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [libraryOpen, setLibraryOpen] = useState(false);
  const [isBuilding, setIsBuilding] = useState(false);
  const [isExporting, setIsExporting] = useState(false);
  const [buildLogs, setBuildLogs] = useState<string[]>([]);
  const [buildResult, setBuildResult] = useState<BuildResult | null>(null);
  const [isDetecting, setIsDetecting] = useState(false);
  const [detectError, setDetectError] = useState<string | null>(null);
  const [detectionReport, setDetectionReport] = useState<SiteDetectionReport | null>(null);
  const [testTargetUrl, setTestTargetUrl] = useState('');
  const [autoFillingStage, setAutoFillingStage] = useState<'details' | 'entries' | 'content' | null>(null);
  const [repoStatus, setRepoStatus] = useState<RepoStatus | null>(null);
  const [repoServerStatus, setRepoServerStatus] = useState<RepoServerStatus | null>(null);

  const fileInputRef = useRef<HTMLInputElement>(null);

  const refreshRepoStatus = () => {
    studioApi
      .getRepoStatus()
      .then(setRepoStatus)
      .catch(() => {});
  };

  // Auto-save active blueprint into Saved Sites library (debounced for 4 GB RAM & keystroke speed)
  useEffect(() => {
    if (!blueprint.meta.id) return;
    const timer = window.setTimeout(() => {
      setSavedSites((prev) => {
        const entry: SavedSiteEntry = {
          id: blueprint.meta.id,
          updatedAt: new Date().toISOString(),
          blueprint,
        };
        const filtered = prev.filter((s) => s.id !== blueprint.meta.id);
        const next = [entry, ...filtered].slice(0, 40);
        try {
          localStorage.setItem(SAVED_SITES_KEY, JSON.stringify(next));
        } catch {
          // Ignore storage quota errors
        }
        return next;
      });
    }, 500);
    return () => window.clearTimeout(timer);
  }, [blueprint]);

  // Check toolchain, repository status, and LAN server on startup
  useEffect(() => {
    studioApi
      .checkToolchain()
      .then(setToolchain)
      .catch(() => {});
    refreshRepoStatus();
    if (isTauriEnv()) {
      studioApi
        .getRepoServerStatus()
        .then(setRepoServerStatus)
        .catch(() => {});
    }
  }, []);

  // Global Ctrl+K shortcut for Command Palette
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        setPaletteOpen((v) => !v);
      } else if (e.key === 'Escape') {
        setPaletteOpen(false);
        setDoctorOpen(false);
        setLibraryOpen(false);
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, []);

  const applyPickedElement = (picked: PickedElement) => {
    const f = picked.targetField;
    const attr = picked.suggestedAttr;
    const spec = {
      selector: picked.selector,
      attr,
      transforms:
        attr === 'href' || attr === 'src' || attr === 'data-src|src'
          ? [{ op: 'prepend_base' as const }]
          : [{ op: 'trim' as const }],
    };

    setBlueprint((currentBp) => {
      const bp = structuredClone(currentBp);
      if (f === 'feeds.popular.card' && bp.feeds.popular) {
        const ext = bp.feeds.popular.pipeline.find((p) => p.type === 'extract_html');
        if (ext && ext.type === 'extract_html') ext.itemSelector = picked.listSelector || picked.selector;
      } else if (f === 'feeds.popular.title' && bp.feeds.popular) {
        bp.feeds.popular.fields.title = spec;
      } else if (f === 'feeds.popular.url' && bp.feeds.popular) {
        bp.feeds.popular.fields.url = { ...spec, attr: 'href' };
      } else if (f === 'feeds.popular.cover' && bp.feeds.popular) {
        bp.feeds.popular.fields.cover = { ...spec, attr: 'data-src|src' };
      } else if (f === 'details.title') {
        bp.details.fields.title = spec;
      } else if (f === 'details.cover') {
        bp.details.fields.cover = { ...spec, attr: 'data-src|src' };
      } else if (f === 'details.synopsis') {
        bp.details.fields.synopsis = { ...spec, all: true, joinWith: '\n\n' };
      } else if (f === 'details.genres') {
        bp.details.fields.genres = { ...spec, all: true };
      } else if (f === 'details.status') {
        bp.details.fields.status = spec;
      } else if (f === 'details.author') {
        bp.details.fields.author = spec;
      } else if (f === 'entries.item') {
        const ext = bp.entries.pipeline.find((p) => p.type === 'extract_html');
        if (ext && ext.type === 'extract_html') ext.itemSelector = picked.listSelector || picked.selector;
      } else if (f === 'entries.name') {
        bp.entries.fields.name = spec;
      } else if (f === 'entries.url') {
        bp.entries.fields.url = { ...spec, attr: 'href' };
      } else if (f === 'entries.number') {
        bp.entries.fields.number = { ...spec, transforms: [{ op: 'extract_number' }] };
      } else if (f === 'entries.date') {
        bp.entries.fields.date = spec;
      } else if (f === 'anime.server' && bp.content.anime) {
        const ext = bp.content.anime.serverPipeline.find((p) => p.type === 'extract_html');
        if (ext && ext.type === 'extract_html') ext.itemSelector = picked.listSelector || picked.selector;
      } else if (f === 'anime.serverName' && bp.content.anime?.serverFields) {
        bp.content.anime.serverFields.name = spec;
      } else if (f === 'anime.serverUrl' && bp.content.anime?.serverFields) {
        bp.content.anime.serverFields.url = spec;
      } else if (f === 'manga.page' && bp.content.manga) {
        bp.content.manga.imageUrl = { ...spec, attr: 'data-src|src' };
      } else if (f === 'novel.content' && bp.content.novel) {
        bp.content.novel.contentSelector = picked.selector;
      }
      return bp;
    });
  };

  const applyPickedRef = useRef(applyPickedElement);
  applyPickedRef.current = applyPickedElement;

  // Subscribe once to WebView2 element picker, network sniffer, and navigation events
  useEffect(() => {
    let unlistenPick = () => {};
    let unlistenNet = () => {};
    let unlistenNav = () => {};

    listenEvent<PickedElement>('studio://element-picked', (picked) => {
      applyPickedRef.current(picked);
      setPickerField(null);
    }).then((fn) => {
      unlistenPick = fn;
    });

    listenEvent<CapturedRequest>('studio://network-captured', (req) => {
      setCapturedRequests((prev) => [req, ...prev].slice(0, 120));
    }).then((fn) => {
      unlistenNet = fn;
    });

    listenEvent<string>('studio://browser-navigated', (url) => {
      setBrowserUrl(url);
      try {
        const u = new URL(url);
        if (u.protocol.startsWith('http') && u.pathname && u.pathname !== '/') {
          setTestTargetUrl(url);
        }
      } catch {
        // ignore invalid navigation URLs
      }
    }).then((fn) => {
      unlistenNav = fn;
    });

    return () => {
      unlistenPick();
      unlistenNet();
      unlistenNav();
    };
  }, []);

  const normalizeSiteUrl = (raw: string) => {
    const t = raw.trim();
    if (!t) return '';
    return /^https?:\/\//i.test(t) ? t : `https://${t}`;
  };

  const handleStartPick = async (fieldKey: string) => {
    if (!fieldKey) {
      setPickerField(null);
      if (isTauriEnv() && browserActive) {
        await studioApi.setPickerMode(false, '').catch(() => {});
      }
      return;
    }
    const next = pickerField === fieldKey ? null : fieldKey;
    setPickerField(next);
    if (next && !browserActive) {
      const isInnerField = !next.startsWith('feeds.');
      const target = normalizeSiteUrl(
        (isInnerField ? testTargetUrl : '') || browserUrl || blueprint.meta.baseUrl,
      );
      if (target) {
        setBrowserUrl(target);
        setNavigateRequest({ url: target, seq: Date.now() });
        setTimeout(() => {
          if (isTauriEnv()) {
            studioApi.setPickerMode(true, next).catch(() => {});
          }
        }, 1200);
      }
      return;
    }
    if (isTauriEnv() && browserActive) {
      await studioApi.setPickerMode(Boolean(next), next || '').catch(() => {});
    }
  };

  const handleSyncCookies = async () => {
    if (!isTauriEnv() || !browserActive) return;
    setIsSyncingCookies(true);
    try {
      const res = await studioApi.syncBrowserSession(browserUrl || blueprint.meta.baseUrl);
      setCookies(res.cookies);
      if (res.userAgent) {
        setBlueprint((prev) => ({
          ...prev,
          http: { ...prev.http, userAgent: res.userAgent },
        }));
      }
    } finally {
      setIsSyncingCookies(false);
    }
  };

  const handleTestStage = async (
    stage: 'popular' | 'latest' | 'search' | 'details' | 'entries' | 'content',
    target?: string,
  ) => {
    let resolvedTarget = target;
    if (!resolvedTarget && (stage === 'details' || stage === 'entries')) {
      resolvedTarget = previewFeed?.items[0]?.url;
    } else if (!resolvedTarget && stage === 'content') {
      resolvedTarget = previewEntries?.[0]?.url;
    }
    if ((stage === 'details' || stage === 'entries' || stage === 'content') && !resolvedTarget) {
      setStageError(
        stage === 'content'
          ? 'Paste a sample URL or run Test Popular + Test List first so XStudio knows which episode/chapter to test.'
          : 'Paste a sample series URL or click Test Popular first.',
      );
      return;
    }

    setStageError(null);
    setIsTesting(true);
    setDrawerOpen(true);
    setDrawerTab('preview');
    try {
      const res = await studioApi.previewStage(blueprint, stage, resolvedTarget || null, 1, cookies);
      if (stage === 'popular' || stage === 'latest' || stage === 'search') {
        setPreviewFeed(res as FeedPage);
      } else if (stage === 'details') {
        setPreviewDetails(res as MediaDetails);
      } else if (stage === 'entries') {
        setPreviewEntries(res as MediaEntry[]);
      } else if (stage === 'content') {
        if (blueprint.meta.mediaType === 'anime') {
          setPreviewVideos(res as { servers: Array<{ name: string; url: string }>; videos: VideoSource[] });
        } else if (blueprint.meta.mediaType === 'manga') {
          setPreviewPages(res as Array<{ index: number; imageUrl: string }>);
        } else {
          setPreviewNovel(res as { html: string; text: string });
        }
      }
    } catch (err) {
      setStageError(String(err));
      setDrawerTab('logs');
      setBuildLogs((prev) => [...prev, `[Preview Error] ${String(err)}`]);
    } finally {
      setIsTesting(false);
    }
  };

  const handleRunHealthCheck = async () => {
    setStageError(null);
    setIsTesting(true);
    try {
      const report = await studioApi.runHealthCheck(blueprint, 'one', cookies);
      setHealthReport(report);
    } catch (err) {
      setStageError(String(err));
      setDrawerOpen(true);
      setDrawerTab('logs');
      setBuildLogs((prev) => [...prev, `[Health Check Error] ${String(err)}`]);
    } finally {
      setIsTesting(false);
    }
  };

  const handleBuild = async () => {
    // 4GB Low-RAM PC optimization: hibernate embedded WebView2 before spawning Gradle JVM
    if (lowRamMode && browserActive && isTauriEnv()) {
      await studioApi.closeTargetBrowser().catch(() => {});
      setBrowserActive(false);
      setPickerField(null);
    }
    setIsBuilding(true);
    setDrawerOpen(true);
    setDrawerTab('logs');
    const target = blueprint.meta.targetFormats[0] || 'aniyomi_apk';
    setBuildLogs([`Starting ${target} build for ${blueprint.meta.name}...`]);
    try {
      const res = await studioApi.buildExtension(blueprint, target, true);
      setBuildResult(res);
      setBuildLogs(res.logs);
      refreshRepoStatus();
    } catch (err) {
      setBuildLogs((prev) => [...prev, `[Build Failed] ${String(err)}`]);
    } finally {
      setIsBuilding(false);
    }
  };

  const handleAutoDetect = async () => {
    const rawTarget = blueprint.meta.baseUrl.trim() || browserUrl.trim();
    const targetUrl = normalizeSiteUrl(rawTarget);
    if (!targetUrl) {
      setDetectError('Paste a website URL above first (e.g. https://example.com).');
      return;
    }
    setDetectError(null);
    setDetectionReport(null);
    setBrowserUrl(targetUrl);
    setIsDetecting(true);
    try {
      if (!isTauriEnv()) {
        setDetectionReport({
          siteTitle: blueprint.meta.name || 'Target Site',
          lang: blueprint.meta.lang || 'en',
          architecture: 'HTML Card Grid (Preview)',
          suggestedMediaType: blueprint.meta.mediaType,
          challengeDetected: false,
          hasNextData: false,
          matchedCardsCount: 12,
          popularSelector: '.anime-card, .film_list-wrap .flw-item',
          titleSelector: 'h3, .title, a',
          urlSelector: 'a',
          coverSelector: 'img',
          nextPageSelector: "a[rel='next'], a.next-page",
          searchUrlTemplate: `${targetUrl.replace(/\/$/, '')}/search?q={{query}}`,
          hints: ['Run in XStudio.exe to scan live target websites.'],
        });
        return;
      }
      const rep = await studioApi.autoDetectSite(targetUrl, blueprint.http.userAgent || null, cookies);
      setDetectionReport(rep);
    } catch (err) {
      const msg = String(err);
      setDetectError(
        `${msg} — Tip: click Open first to load the site in the right-hand browser, then click Auto-Detect again.`,
      );
      setBuildLogs((prev) => [...prev, `[Auto-Detect Error] ${msg}`]);
    } finally {
      setIsDetecting(false);
    }
  };

  const handleApplyDetection = (rep: SiteDetectionReport) => {
    const bp =
      rep.suggestedMediaType !== blueprint.meta.mediaType
        ? createStarterBlueprint(rep.suggestedMediaType)
        : structuredClone(blueprint);
    const scannedUrl = normalizeSiteUrl(blueprint.meta.baseUrl || browserUrl);
    let siteOrigin = scannedUrl;
    try {
      if (scannedUrl) siteOrigin = new URL(scannedUrl).origin;
    } catch {
      // keep raw
    }
    bp.meta.baseUrl = siteOrigin || blueprint.meta.baseUrl;
    bp.http = structuredClone(blueprint.http);
    const cleanSlug =
      rep.siteTitle
        .toLowerCase()
        .replace(/[^a-z0-9]+/g, '')
        .slice(0, 18) || 'customsite';
    bp.meta.name = rep.siteTitle.split('|')[0].split('-')[0].trim().slice(0, 32) || bp.meta.name;
    bp.meta.lang = rep.lang || bp.meta.lang;
    bp.meta.id =
      rep.suggestedMediaType === 'anime'
        ? `eu.kanade.tachiyomi.animeextension.${bp.meta.lang}.${cleanSlug}`
        : rep.suggestedMediaType === 'manga'
        ? `eu.kanade.tachiyomi.extension.${bp.meta.lang}.${cleanSlug}`
        : `org.aniyomistudio.novel.${bp.meta.lang}.${cleanSlug}`;

    const COVER_ATTRS = 'data-src|data-lazy-src|data-original|data-cfsrc|data-echo|src|srcset';

    if (bp.feeds.popular) {
      const req = bp.feeds.popular.pipeline.find((p) => p.type === 'http_request');
      if (req && req.type === 'http_request') {
        if (rep.nextPageUrlTemplate) {
          req.method = 'GET';
          req.url = rep.nextPageUrlTemplate;
        } else if (scannedUrl) {
          req.method = 'GET';
          req.url = scannedUrl;
        }
      }
      if (rep.popularSelector) {
        const ext = bp.feeds.popular.pipeline.find((p) => p.type === 'extract_html');
        if (ext && ext.type === 'extract_html') {
          ext.itemSelector = rep.popularSelector;
        }
        bp.feeds.popular.fields.title = {
          selector: rep.titleSelector || 'a',
          transforms: [{ op: 'trim' }],
        };
        bp.feeds.popular.fields.url = {
          selector: rep.urlSelector || 'a',
          attr: 'href',
          transforms: [{ op: 'prepend_base' }],
        };
        if (rep.coverSelector) {
          bp.feeds.popular.fields.cover = {
            selector: rep.coverSelector,
            attr: COVER_ATTRS,
            transforms: [{ op: 'prepend_base' }],
          };
        }
        if (rep.nextPageSelector) {
          bp.feeds.popular.hasNextSelector = rep.nextPageSelector;
        }
      } else if (rep.scriptSelector && rep.scriptItemsPath) {
        const httpStep =
          req ||
          ({
            type: 'http_request' as const,
            method: 'GET' as const,
            url: scannedUrl || '{{baseUrl}}',
            saveAs: 'page',
          });
        bp.feeds.popular.pipeline = [
          httpStep,
          {
            type: 'extract_script_json',
            sourceVar: 'page',
            scriptSelector: rep.scriptSelector,
            captureGroup: 1,
            saveAs: 'ssr_json',
          },
          {
            type: 'extract_json',
            sourceVar: 'ssr_json',
            itemsPath: rep.scriptItemsPath,
            saveAs: 'items',
          },
        ];
        if (rep.scriptTitlePath) {
          bp.feeds.popular.fields.title = { jsonPath: rep.scriptTitlePath, transforms: [{ op: 'trim' }] };
        }
        if (rep.scriptUrlPath) {
          bp.feeds.popular.fields.url = { jsonPath: rep.scriptUrlPath, transforms: [{ op: 'prepend_base' }] };
        }
        if (rep.scriptCoverPath) {
          bp.feeds.popular.fields.cover = { jsonPath: rep.scriptCoverPath, transforms: [{ op: 'prepend_base' }] };
        }
      }

      if (bp.feeds.latest) {
        bp.feeds.latest = structuredClone(bp.feeds.popular);
      }
    }

    if (bp.feeds.search && rep.searchUrlTemplate) {
      const req = bp.feeds.search.pipeline.find((p) => p.type === 'http_request');
      if (req && req.type === 'http_request') {
        req.method = 'GET';
        req.url = rep.searchUrlTemplate;
      }
      if (rep.popularSelector) {
        const sext = bp.feeds.search.pipeline.find((p) => p.type === 'extract_html');
        if (sext && sext.type === 'extract_html') {
          sext.itemSelector = rep.popularSelector;
        }
        bp.feeds.search.fields = structuredClone(bp.feeds.popular!.fields);
      }
    }

    if (rep.sampleItemUrl) {
      setTestTargetUrl(rep.sampleItemUrl);
    }

    if (rep.detailsTitleSelector) {
      bp.details.fields.title = { selector: rep.detailsTitleSelector, transforms: [{ op: 'trim' }] };
    }
    if (rep.detailsCoverSelector) {
      bp.details.fields.cover = {
        selector: rep.detailsCoverSelector,
        attr: COVER_ATTRS,
        transforms: [{ op: 'prepend_base' }],
      };
    }
    if (rep.detailsSynopsisSelector) {
      bp.details.fields.synopsis = {
        selector: rep.detailsSynopsisSelector,
        all: true,
        joinWith: '\n\n',
        transforms: [{ op: 'trim' }],
      };
    }
    if (rep.detailsGenresSelector) {
      bp.details.fields.genres = {
        selector: rep.detailsGenresSelector,
        all: true,
        transforms: [{ op: 'trim' }],
      };
    }
    if (rep.detailsStatusSelector) {
      bp.details.fields.status = { selector: rep.detailsStatusSelector, transforms: [{ op: 'trim' }] };
    }
    if (rep.entriesItemSelector) {
      const eExt = bp.entries.pipeline.find((p) => p.type === 'extract_html');
      if (eExt && eExt.type === 'extract_html') eExt.itemSelector = rep.entriesItemSelector;
      if (rep.entriesNameSelector) {
        bp.entries.fields.name = { selector: rep.entriesNameSelector, transforms: [{ op: 'trim' }] };
      }
      if (rep.entriesUrlSelector) {
        bp.entries.fields.url = {
          selector: rep.entriesUrlSelector,
          attr: 'href',
          transforms: [{ op: 'prepend_base' }],
        };
      }
    }
    if (bp.meta.mediaType === 'anime' && bp.content.anime && rep.animeServerSelector) {
      const srvExt = bp.content.anime.serverPipeline.find((p) => p.type === 'extract_html');
      if (srvExt && srvExt.type === 'extract_html') srvExt.itemSelector = rep.animeServerSelector;
      if (bp.content.anime.serverFields && rep.animeServerAttr) {
        bp.content.anime.serverFields.url = {
          selector: ':self',
          attr: rep.animeServerAttr,
          transforms: [{ op: 'prepend_base' }],
        };
      }
    }

    setBlueprint(bp);
    setWizardStep(2);
  };

  const handleAutoFillStage = async (
    stage: 'details' | 'entries' | 'content',
    explicitTarget?: string,
  ) => {
    const COVER_ATTRS = 'data-src|data-lazy-src|data-original|data-cfsrc|data-echo|src|srcset';
    const rawTarget =
      explicitTarget?.trim() ||
      testTargetUrl.trim() ||
      browserUrl.trim() ||
      previewFeed?.items[0]?.url ||
      blueprint.meta.baseUrl.trim();
    const targetUrl = normalizeSiteUrl(rawTarget);
    if (!targetUrl) {
      setStageError('Open a series or chapter page in the right browser first, then click Auto-Fill.');
      return;
    }
    setStageError(null);
    setAutoFillingStage(stage);
    try {
      const rep = isTauriEnv()
        ? await studioApi.autoDetectSite(targetUrl, blueprint.http.userAgent || null, cookies)
        : ({
            siteTitle: blueprint.meta.name,
            lang: blueprint.meta.lang,
            architecture: 'HTML (Preview)',
            suggestedMediaType: blueprint.meta.mediaType,
            challengeDetected: false,
            hasNextData: false,
            matchedCardsCount: 0,
            detailsTitleSelector: 'h1',
            detailsCoverSelector: 'img.poster, .cover img',
            detailsSynopsisSelector: '.synopsis, .description',
            detailsGenresSelector: '.genres a',
            detailsStatusSelector: '.status',
            entriesItemSelector: '.episode-list li, .chapter-list li',
            entriesNameSelector: 'a',
            entriesUrlSelector: 'a',
            entriesCount: 12,
            animeServerSelector: '.server-btn, .server-item',
            animeServerAttr: 'data-embed|data-video|data-src|src|href',
            mangaPageSelector: '.reading-content img',
            novelContentSelector: '#chapter-content, .reading-content',
            hints: ['Preview Auto-Fill applied'],
          } as SiteDetectionReport);

      let matchedSomething = false;
      setBlueprint((currentBp) => {
        const bp = structuredClone(currentBp);
        if (stage === 'details') {
          if (rep.detailsTitleSelector) {
            bp.details.fields.title = { selector: rep.detailsTitleSelector, transforms: [{ op: 'trim' }] };
            matchedSomething = true;
          }
          if (rep.detailsCoverSelector) {
            bp.details.fields.cover = {
              selector: rep.detailsCoverSelector,
              attr: COVER_ATTRS,
              transforms: [{ op: 'prepend_base' }],
            };
            matchedSomething = true;
          }
          if (rep.detailsSynopsisSelector) {
            bp.details.fields.synopsis = {
              selector: rep.detailsSynopsisSelector,
              all: true,
              joinWith: '\n\n',
              transforms: [{ op: 'trim' }],
            };
            matchedSomething = true;
          }
          if (rep.detailsGenresSelector) {
            bp.details.fields.genres = {
              selector: rep.detailsGenresSelector,
              all: true,
              transforms: [{ op: 'trim' }],
            };
            matchedSomething = true;
          }
          if (rep.detailsStatusSelector) {
            bp.details.fields.status = {
              selector: rep.detailsStatusSelector,
              transforms: [{ op: 'trim' }],
            };
            matchedSomething = true;
          }
        } else if (stage === 'entries') {
          if (rep.entriesItemSelector) {
            const ext = bp.entries.pipeline.find((p) => p.type === 'extract_html');
            if (ext && ext.type === 'extract_html') ext.itemSelector = rep.entriesItemSelector;
            if (rep.entriesNameSelector) {
              bp.entries.fields.name = { selector: rep.entriesNameSelector, transforms: [{ op: 'trim' }] };
            }
            if (rep.entriesUrlSelector) {
              bp.entries.fields.url = {
                selector: rep.entriesUrlSelector,
                attr: 'href',
                transforms: [{ op: 'prepend_base' }],
              };
            }
            matchedSomething = true;
          }
        } else if (stage === 'content') {
          if (bp.meta.mediaType === 'anime' && bp.content.anime && rep.animeServerSelector) {
            const srvExt = bp.content.anime.serverPipeline.find((p) => p.type === 'extract_html');
            if (srvExt && srvExt.type === 'extract_html') srvExt.itemSelector = rep.animeServerSelector;
            if (bp.content.anime.serverFields && rep.animeServerAttr) {
              bp.content.anime.serverFields.url = {
                selector: ':self',
                attr: rep.animeServerAttr,
                transforms: [{ op: 'prepend_base' }],
              };
            }
            matchedSomething = true;
          } else if (bp.meta.mediaType === 'manga' && bp.content.manga && rep.mangaPageSelector) {
            bp.content.manga.imageUrl = {
              selector: rep.mangaPageSelector,
              attr: COVER_ATTRS,
              transforms: [{ op: 'prepend_base' }],
            };
            matchedSomething = true;
          } else if (bp.meta.mediaType === 'novel' && bp.content.novel && rep.novelContentSelector) {
            bp.content.novel.contentSelector = rep.novelContentSelector;
            matchedSomething = true;
          }
        }
        return bp;
      });

      if (!matchedSomething) {
        setStageError(
          `No ${stage} selectors auto-matched at ${targetUrl}. Navigate to a ${
            stage === 'content' ? 'watch/read' : 'series info'
          } page in the browser or use Pick.`,
        );
      } else {
        setBuildLogs((prev) => [...prev, `[Auto-Fill ${stage}] Updated selectors from ${targetUrl}`]);
      }
    } catch (err) {
      setStageError(`Auto-Fill failed: ${String(err)}`);
    } finally {
      setAutoFillingStage(null);
    }
  };

  const handleRemoveRepoEntry = async (pkgOrId: string) => {
    if (!isTauriEnv()) return;
    const next = await studioApi.removeRepoEntry(pkgOrId).catch(() => null);
    if (next) setRepoStatus(next);
  };

  const handleCopyRepoIndex = async (kind: 'apk' | 'plugins') => {
    if (!isTauriEnv()) return;
    const raw = await studioApi.readRepoIndexJson(kind).catch(() => '[]');
    navigator.clipboard.writeText(raw);
    setBuildLogs((prev) => [
      ...prev,
      `Copied ${kind === 'apk' ? 'index.min.json' : 'plugins.min.json'} to clipboard.`,
    ]);
  };

  const handleExportSource = async () => {
    setIsExporting(true);
    setDrawerOpen(true);
    setDrawerTab('logs');
    const target = blueprint.meta.targetFormats[0] || 'aniyomi_apk';
    try {
      if (!isTauriEnv()) {
        const res = await studioApi.generateCodePreview(blueprint, target).catch(() => null);
        setBuildLogs((prev) => [
          ...prev,
          res
            ? `[Export Preview] Generated ${Object.keys(res.files).length} source file(s). Run desktop XStudio to write folder & icons.`
            : '[Export Preview] Run inside desktop XStudio to export the full Kotlin/Gradle project or JS plugin folder.',
        ]);
        return;
      }
      const res = await studioApi.exportGeneratedSource(blueprint, target);
      setBuildLogs((prev) => [
        ...prev,
        `[Source Exported] ${res.fileCount} ${res.kind.toUpperCase()} file(s) written to: ${res.exportDir}`,
      ]);
      await studioApi.openFolder(res.exportDir).catch(() => {});
    } catch (err) {
      setBuildLogs((prev) => [...prev, `[Source Export Failed] ${String(err)}`]);
    } finally {
      setIsExporting(false);
    }
  };

  const handleToggleRepoServer = async () => {
    if (!isTauriEnv()) return;
    try {
      const next = repoServerStatus?.running
        ? await studioApi.stopRepoServer()
        : await studioApi.startRepoServer(8787);
      setRepoServerStatus(next);
      if (next.running) {
        setBuildLogs((prev) => [
          ...prev,
          `[Wi-Fi Repo Live] Add ${next.aniyomiRepoUrl} in Aniyomi/Kuukiyomi/Mihon (or ${next.lnreaderRepoUrl} in LNReader).`,
        ]);
      } else {
        setBuildLogs((prev) => [...prev, '[Wi-Fi Repo Stopped]']);
      }
    } catch (err) {
      setBuildLogs((prev) => [...prev, `[Wi-Fi Repo Error] ${String(err)}`]);
    }
  };

  const handleOpenRepoFolder = async () => {
    if (!isTauriEnv() || !repoStatus?.repoDir) return;
    await studioApi.openFolder(repoStatus.repoDir).catch(() => {});
  };

  const handleDeleteSavedSite = (id: string) => {
    setSavedSites((prev) => {
      const next = prev.filter((s) => s.id !== id);
      try {
        localStorage.setItem(SAVED_SITES_KEY, JSON.stringify(next));
      } catch {
        // Ignore
      }
      return next;
    });
  };

  const handleAdbInstall = async () => {
    if (!buildResult) return;
    setDrawerOpen(true);
    setDrawerTab('logs');
    try {
      const msg = await studioApi.adbInstall(buildResult.artifactPath);
      setBuildLogs((prev) => [...prev, `[ADB Install] ${msg}`]);
    } catch (err) {
      setBuildLogs((prev) => [...prev, `[ADB Error] ${String(err)}`]);
    }
  };

  const handleImportRequest = (req: CapturedRequest) => {
    const bp = structuredClone(blueprint);
    const reqStep = {
      type: 'http_request' as const,
      method: (req.method === 'POST' ? 'POST' : 'GET') as 'GET' | 'POST',
      url: req.url,
      headers: req.headers,
      saveAs: 'api_resp',
    };

    const findJsonArrayPath = (
      node: unknown,
      prefix = '$',
      depth = 0,
    ): { path: string; sample: Record<string, unknown> } | null => {
      if (depth > 3 || !node || typeof node !== 'object') return null;
      if (Array.isArray(node)) {
        const obj = node.find((x) => x && typeof x === 'object' && !Array.isArray(x)) as
          | Record<string, unknown>
          | undefined;
        return obj ? { path: prefix, sample: obj } : null;
      }
      const entries = Object.entries(node as Record<string, unknown>);
      const priority = ['data', 'results', 'items', 'episodes', 'chapters', 'sources', 'list', 'records'];
      entries.sort((a, b) => {
        const ia = priority.indexOf(a[0].toLowerCase());
        const ib = priority.indexOf(b[0].toLowerCase());
        return (ia === -1 ? 99 : ia) - (ib === -1 ? 99 : ib);
      });
      for (const [k, v] of entries) {
        const nextPath = /^[a-zA-Z_][a-zA-Z0-9_]*$/.test(k) ? `${prefix}.${k}` : `${prefix}["${k}"]`;
        const hit = findJsonArrayPath(v, nextPath, depth + 1);
        if (hit) return hit;
      }
      return null;
    };

    let parsedJson: unknown = null;
    if (req.responsePreview && /^[\s]*[{[]/.test(req.responsePreview)) {
      try {
        parsedJson = JSON.parse(req.responsePreview);
      } catch {
        // truncated preview may not close; try finding keys via regex fallback below
      }
    }

    if (req.kind === 'media' && bp.content.anime) {
      bp.content.anime.videoPipeline = [
        {
          type: 'http_request',
          method: 'GET',
          url: req.url,
          headers: req.headers,
          saveAs: 'stream_url',
        },
        {
          type: 'host_resolve',
          urlVar: 'stream_url',
          saveAs: 'videos',
        },
      ];
      setBlueprint(bp);
      setBuildLogs((prev) => [...prev, `[Network Import] Wired media stream into Step 5 Video Pipeline.`]);
      return;
    }

    const arrayMatch = parsedJson ? findJsonArrayPath(parsedJson) : null;
    const pickKey = (sample: Record<string, unknown>, candidates: string[]) =>
      candidates.find((c) => Object.keys(sample).some((k) => k.toLowerCase() === c.toLowerCase()));

    if (wizardStep <= 2 && bp.feeds.popular) {
      if (arrayMatch) {
        const keys = Object.keys(arrayMatch.sample);
        const titleKey = pickKey(arrayMatch.sample, ['title', 'name', 'romaji', 'english']) || keys[0] || 'title';
        const urlKey = pickKey(arrayMatch.sample, ['url', 'slug', 'id', 'hid', 'href']) || 'id';
        const coverKey = pickKey(arrayMatch.sample, ['cover', 'poster', 'image', 'thumbnail', 'banner']);
        bp.feeds.popular.pipeline = [
          reqStep,
          {
            type: 'extract_json',
            sourceVar: 'api_resp',
            itemsPath: `${arrayMatch.path}[*]`,
            saveAs: 'items',
          },
        ];
        bp.feeds.popular.fields.title = { jsonPath: `$.${titleKey}`, transforms: [{ op: 'trim' }] };
        bp.feeds.popular.fields.url = { jsonPath: `$.${urlKey}`, transforms: [{ op: 'prepend_base' }] };
        if (coverKey) {
          bp.feeds.popular.fields.cover = { jsonPath: `$.${coverKey}`, transforms: [{ op: 'prepend_base' }] };
        }
      } else {
        bp.feeds.popular.pipeline = [reqStep, ...bp.feeds.popular.pipeline.slice(1)];
      }
    } else if (wizardStep === 3) {
      bp.details.pipeline = [reqStep];
    } else if (wizardStep === 4) {
      if (arrayMatch) {
        const nameKey = pickKey(arrayMatch.sample, ['title', 'name', 'episode', 'chapter']) || 'title';
        const urlKey = pickKey(arrayMatch.sample, ['url', 'session', 'slug', 'id', 'hid']) || 'id';
        bp.entries.pipeline = [
          reqStep,
          {
            type: 'extract_json',
            sourceVar: 'api_resp',
            itemsPath: `${arrayMatch.path}[*]`,
            saveAs: 'items',
          },
        ];
        bp.entries.fields.name = { jsonPath: `$.${nameKey}`, transforms: [{ op: 'trim' }] };
        bp.entries.fields.url = { jsonPath: `$.${urlKey}`, transforms: [{ op: 'prepend_base' }] };
      } else {
        bp.entries.pipeline = [reqStep, ...bp.entries.pipeline.slice(1)];
      }
    } else if (wizardStep === 5 && bp.content.anime) {
      bp.content.anime.videoPipeline = [
        reqStep,
        ...(arrayMatch
          ? [
              {
                type: 'extract_json' as const,
                sourceVar: 'api_resp',
                itemsPath: `${arrayMatch.path}[*]`,
                saveAs: 'videos',
              },
            ]
          : bp.content.anime.videoPipeline),
      ];
    }
    setBlueprint(bp);
    setBuildLogs((prev) => [
      ...prev,
      arrayMatch
        ? `[Network Import] Auto-mapped JSON array "${arrayMatch.path}" from ${req.url}`
        : `[Network Import] Attached ${req.method} ${req.url} to Step ${wizardStep}`,
    ]);
  };

  const handleExportBlueprint = () => {
    const blob = new Blob([JSON.stringify(blueprint, null, 2)], { type: 'application/json' });
    const a = document.createElement('a');
    a.href = URL.createObjectURL(blob);
    a.download = `${blueprint.meta.name.toLowerCase().replace(/[^a-z0-9]+/g, '-')}.aniyomi-bp.json`;
    a.click();
  };

  const paletteActions: PaletteAction[] = [
    { id: 'easy', label: 'Switch to Easy 5-Step Wizard', run: () => setMode('easy') },
    { id: 'power', label: 'Switch to Power Pipeline Mode', run: () => setMode('power') },
    { id: 'health', label: 'Run Full Health Check', hint: 'Test all stages', run: handleRunHealthCheck },
    { id: 'build', label: 'Build & Sign Extension', hint: 'APK / JS', run: handleBuild },
    { id: 'doctor', label: 'Open Toolchain Doctor', run: () => setDoctorOpen(true) },
    { id: 'preset-anime', label: 'New Anime Blueprint Preset', run: () => setBlueprint(createStarterBlueprint('anime')) },
    { id: 'preset-manga', label: 'New Manga Blueprint Preset', run: () => setBlueprint(createStarterBlueprint('manga')) },
    { id: 'preset-novel', label: 'New Novel Blueprint Preset', run: () => setBlueprint(createStarterBlueprint('novel')) },
  ];

  return (
    <div className="flex h-screen w-screen flex-col overflow-hidden bg-[#09090B] text-[#FAFAFA]">
      <input
        ref={fileInputRef}
        type="file"
        accept=".json"
        className="hidden"
        onChange={async (e) => {
          const f = e.target.files?.[0];
          if (!f) return;
          try {
            const parsed = JSON.parse(await f.text()) as Blueprint;
            setBlueprint(parsed);
            setBrowserUrl(parsed.meta.baseUrl);
          } catch (err) {
            setBuildLogs([`Invalid blueprint JSON: ${String(err)}`]);
          }
        }}
      />

      <TopBar
        name={blueprint.meta.name}
        mediaType={blueprint.meta.mediaType}
        mode={mode}
        onModeChange={setMode}
        lowRamMode={lowRamMode}
        onToggleLowRam={() => setLowRamMode((v) => !v)}
        toolchain={toolchain}
        onOpenDoctor={() => setDoctorOpen(true)}
        onOpenPalette={() => setPaletteOpen(true)}
        savedCount={savedSites.length}
        onOpenLibrary={() => setLibraryOpen(true)}
        onImportBlueprint={() => fileInputRef.current?.click()}
        onExportBlueprint={handleExportBlueprint}
        onBuild={handleBuild}
        isBuilding={isBuilding}
      />

      <main className="flex flex-1 min-h-0">
        {/* Left Studio Panel */}
        <aside className="flex w-[420px] xl:w-[460px] shrink-0 flex-col border-r border-[#27272A] bg-[#0C0C0E]">
          {mode === 'easy' ? (
            <EasyWizard
              blueprint={blueprint}
              onChange={(next) => {
                setBlueprint(next);
                if (!browserActive && next.meta.baseUrl !== blueprint.meta.baseUrl) {
                  setBrowserUrl(next.meta.baseUrl);
                }
              }}
              step={wizardStep}
              onStepChange={(s) => {
                setWizardStep(s);
                setStageError(null);
              }}
              pickerField={pickerField}
              onStartPick={handleStartPick}
              onOpenUrlInBrowser={(u) => {
                const target = normalizeSiteUrl(u);
                if (!target) {
                  setDetectError('Enter a website URL first.');
                  return;
                }
                setDetectError(null);
                setBrowserUrl(target);
                setNavigateRequest({ url: target, seq: Date.now() });
              }}
              onAutoDetect={handleAutoDetect}
              isDetecting={isDetecting}
              detectError={detectError}
              detectionReport={detectionReport}
              onApplyDetection={handleApplyDetection}
              onAutoFillStage={handleAutoFillStage}
              autoFillingStage={autoFillingStage}
              testTargetUrl={testTargetUrl}
              onTestTargetUrlChange={setTestTargetUrl}
              onTestStage={handleTestStage}
              stageError={stageError}
              onRunHealthCheck={handleRunHealthCheck}
              healthReport={healthReport}
              isTesting={isTesting}
              onBuild={handleBuild}
              isBuilding={isBuilding}
              onExportSource={handleExportSource}
              isExporting={isExporting}
              buildResult={buildResult}
              onAdbInstall={handleAdbInstall}
            />
          ) : (
            <PowerPipeline blueprint={blueprint} onChange={setBlueprint} />
          )}
        </aside>

        {/* Right: Embedded WebView2 + Bottom Drawer */}
        <section className="flex flex-1 flex-col min-w-0 min-h-0">
          <BrowserPane
            baseUrl={blueprint.meta.baseUrl}
            currentUrl={browserUrl}
            onUrlChange={setBrowserUrl}
            browserActive={browserActive}
            onSetBrowserActive={setBrowserActive}
            pickerField={pickerField}
            onStopPicker={() => handleStartPick(pickerField || '')}
            cookiesCount={cookies.length}
            onSyncCookies={handleSyncCookies}
            isSyncingCookies={isSyncingCookies}
            hideNativeWebview={doctorOpen || paletteOpen || libraryOpen}
            navigateRequest={navigateRequest}
          />

          <BottomDrawer
            open={drawerOpen}
            onToggleOpen={() => setDrawerOpen((v) => !v)}
            tab={drawerTab}
            onTabChange={setDrawerTab}
            capturedRequests={capturedRequests}
            onClearRequests={() => setCapturedRequests([])}
            onImportRequest={handleImportRequest}
            previewFeed={previewFeed}
            previewDetails={previewDetails}
            previewEntries={previewEntries}
            previewVideos={previewVideos}
            previewPages={previewPages}
            previewNovel={previewNovel}
            onPreviewSeries={(url) => {
              setBrowserUrl(url);
              handleTestStage('details', url);
            }}
            onPreviewEntry={(url) => {
              setBrowserUrl(url);
              handleTestStage('content', url);
            }}
            buildLogs={buildLogs}
            buildResult={buildResult}
            repoStatus={repoStatus}
            onRefreshRepo={refreshRepoStatus}
            onRemoveRepoEntry={handleRemoveRepoEntry}
            onCopyRepoIndex={handleCopyRepoIndex}
            repoServerStatus={repoServerStatus}
            onToggleRepoServer={handleToggleRepoServer}
            onOpenRepoFolder={handleOpenRepoFolder}
          />
        </section>
      </main>

      <SavedSitesModal
        open={libraryOpen}
        sites={savedSites}
        activeId={blueprint.meta.id}
        onSelect={(bp) => {
          setBlueprint(bp);
          setBrowserUrl(bp.meta.baseUrl);
          setHealthReport(null);
          setDetectionReport(null);
        }}
        onNew={(mediaType) => {
          const fresh = createStarterBlueprint(mediaType);
          fresh.meta.id = `${fresh.meta.id}${Date.now().toString().slice(-4)}`;
          setBlueprint(fresh);
          setBrowserUrl(fresh.meta.baseUrl);
          setWizardStep(1);
        }}
        onDelete={handleDeleteSavedSite}
        onClose={() => setLibraryOpen(false)}
      />

      <DoctorModal
        open={doctorOpen}
        report={toolchain}
        onRefresh={() => studioApi.checkToolchain().then(setToolchain).catch(() => {})}
        onClose={() => setDoctorOpen(false)}
      />

      <CommandPalette
        open={paletteOpen}
        onClose={() => setPaletteOpen(false)}
        actions={paletteActions}
      />
    </div>
  );
}
