import type { Blueprint, MediaType } from '../types/blueprint';

export function createStarterBlueprint(mediaType: MediaType): Blueprint {
  if (mediaType === 'manga') {
    return {
      schemaVersion: 1,
      meta: {
        id: 'eu.kanade.tachiyomi.extension.en.custommanga',
        name: 'Custom Manga',
        mediaType: 'manga',
        targetFormats: ['mihon_apk', 'aniyomi_apk'],
        baseUrl: 'https://manga.example.com',
        lang: 'en',
        versionCode: 1,
        nsfw: false,
      },
      http: {
        defaultHeaders: { Referer: 'https://manga.example.com/' },
        rateLimitPerSecond: 2,
        timeoutSecs: 30,
        useWebviewSession: true,
      },
      feeds: {
        popular: {
          pipeline: [
            { type: 'http_request', method: 'GET', url: '{{baseUrl}}/popular?page={{page}}', saveAs: 'html' },
            { type: 'extract_html', sourceVar: 'html', itemSelector: 'div.manga-card', saveAs: 'items' },
          ],
          itemsVar: 'items',
          hasNextSelector: 'a.next',
          pagination: { type: 'page', start: 1, step: 1 },
          fields: {
            title: { selector: 'h3.title', transforms: [{ op: 'trim' }] },
            url: { selector: 'a', attr: 'href', transforms: [{ op: 'prepend_base' }] },
            cover: { selector: 'img', attr: 'data-src|src', transforms: [{ op: 'prepend_base' }] },
          },
        },
        latest: {
          pipeline: [
            { type: 'http_request', method: 'GET', url: '{{baseUrl}}/latest?page={{page}}', saveAs: 'html' },
            { type: 'extract_html', sourceVar: 'html', itemSelector: 'div.manga-card', saveAs: 'items' },
          ],
          itemsVar: 'items',
          hasNextSelector: 'a.next',
          pagination: { type: 'page', start: 1, step: 1 },
          fields: {
            title: { selector: 'h3.title', transforms: [{ op: 'trim' }] },
            url: { selector: 'a', attr: 'href', transforms: [{ op: 'prepend_base' }] },
            cover: { selector: 'img', attr: 'data-src|src', transforms: [{ op: 'prepend_base' }] },
          },
        },
        search: {
          pipeline: [
            { type: 'http_request', method: 'GET', url: '{{baseUrl}}/search?q={{urlEncodedQuery}}&page={{page}}', saveAs: 'html' },
            { type: 'extract_html', sourceVar: 'html', itemSelector: 'div.manga-card', saveAs: 'items' },
          ],
          itemsVar: 'items',
          pagination: { type: 'page', start: 1, step: 1 },
          fields: {
            title: { selector: 'h3.title', transforms: [{ op: 'trim' }] },
            url: { selector: 'a', attr: 'href', transforms: [{ op: 'prepend_base' }] },
            cover: { selector: 'img', attr: 'data-src|src', transforms: [{ op: 'prepend_base' }] },
          },
        },
      },
      details: {
        pipeline: [{ type: 'http_request', method: 'GET', url: '{{url}}', saveAs: 'page' }],
        sourceVar: 'page',
        fields: {
          title: { selector: 'h1.title', transforms: [{ op: 'trim' }] },
          cover: { selector: 'img.poster', attr: 'data-src|src', transforms: [{ op: 'prepend_base' }] },
          synopsis: { selector: '.synopsis p', all: true, joinWith: '\n\n', transforms: [{ op: 'trim' }] },
          genres: { selector: '.genres a', all: true, transforms: [{ op: 'trim' }] },
          status: { selector: '.status', transforms: [{ op: 'trim' }] },
          author: { selector: '.author', transforms: [{ op: 'trim' }] },
        },
      },
      entries: {
        kind: 'chapters',
        pipeline: [
          { type: 'http_request', method: 'GET', url: '{{url}}', saveAs: 'page' },
          { type: 'extract_html', sourceVar: 'page', itemSelector: 'ul.chapters li', saveAs: 'items' },
        ],
        itemsVar: 'items',
        reverseOrder: true,
        fields: {
          name: { selector: 'a', transforms: [{ op: 'trim' }] },
          url: { selector: 'a', attr: 'href', transforms: [{ op: 'prepend_base' }] },
          number: { selector: 'a', transforms: [{ op: 'extract_number' }] },
        },
      },
      content: {
        manga: {
          pagePipeline: [
            { type: 'http_request', method: 'GET', url: '{{url}}', saveAs: 'ch' },
            { type: 'extract_html', sourceVar: 'ch', itemSelector: 'div.reader img', saveAs: 'pages' },
          ],
          pagesVar: 'pages',
          imageUrl: { selector: 'img', attr: 'data-src|src', transforms: [{ op: 'prepend_base' }] },
        },
      },
    };
  }

  if (mediaType === 'novel') {
    return {
      schemaVersion: 1,
      meta: {
        id: 'org.aniyomistudio.novel.en.customnovel',
        name: 'Custom Novel',
        mediaType: 'novel',
        targetFormats: ['ln_reader_js', 'tsundoku_novel_apk'],
        baseUrl: 'https://novel.example.com',
        lang: 'en',
        versionCode: 1,
        nsfw: false,
      },
      http: {
        defaultHeaders: { Referer: 'https://novel.example.com/' },
        rateLimitPerSecond: 2,
        timeoutSecs: 30,
        useWebviewSession: true,
      },
      feeds: {
        popular: {
          pipeline: [
            { type: 'http_request', method: 'GET', url: '{{baseUrl}}/popular?page={{page}}', saveAs: 'html' },
            { type: 'extract_html', sourceVar: 'html', itemSelector: 'div.novel-card', saveAs: 'items' },
          ],
          itemsVar: 'items',
          hasNextSelector: 'a.next',
          pagination: { type: 'page', start: 1, step: 1 },
          fields: {
            title: { selector: 'h3.title', transforms: [{ op: 'trim' }] },
            url: { selector: 'a', attr: 'href', transforms: [{ op: 'prepend_base' }] },
            cover: { selector: 'img', attr: 'data-src|src', transforms: [{ op: 'prepend_base' }] },
          },
        },
        latest: {
          pipeline: [
            { type: 'http_request', method: 'GET', url: '{{baseUrl}}/latest?page={{page}}', saveAs: 'html' },
            { type: 'extract_html', sourceVar: 'html', itemSelector: 'div.novel-card', saveAs: 'items' },
          ],
          itemsVar: 'items',
          pagination: { type: 'page', start: 1, step: 1 },
          fields: {
            title: { selector: 'h3.title', transforms: [{ op: 'trim' }] },
            url: { selector: 'a', attr: 'href', transforms: [{ op: 'prepend_base' }] },
            cover: { selector: 'img', attr: 'data-src|src', transforms: [{ op: 'prepend_base' }] },
          },
        },
        search: {
          pipeline: [
            { type: 'http_request', method: 'GET', url: '{{baseUrl}}/search?q={{urlEncodedQuery}}&page={{page}}', saveAs: 'html' },
            { type: 'extract_html', sourceVar: 'html', itemSelector: 'div.novel-card', saveAs: 'items' },
          ],
          itemsVar: 'items',
          pagination: { type: 'page', start: 1, step: 1 },
          fields: {
            title: { selector: 'h3.title', transforms: [{ op: 'trim' }] },
            url: { selector: 'a', attr: 'href', transforms: [{ op: 'prepend_base' }] },
            cover: { selector: 'img', attr: 'data-src|src', transforms: [{ op: 'prepend_base' }] },
          },
        },
      },
      details: {
        pipeline: [{ type: 'http_request', method: 'GET', url: '{{url}}', saveAs: 'page' }],
        sourceVar: 'page',
        fields: {
          title: { selector: 'h1.title', transforms: [{ op: 'trim' }] },
          cover: { selector: 'img.poster', attr: 'data-src|src', transforms: [{ op: 'prepend_base' }] },
          synopsis: { selector: '.synopsis p', all: true, joinWith: '\n\n', transforms: [{ op: 'trim' }] },
          genres: { selector: '.genres a', all: true, transforms: [{ op: 'trim' }] },
          status: { selector: '.status', transforms: [{ op: 'trim' }] },
          author: { selector: '.author', transforms: [{ op: 'trim' }] },
        },
      },
      entries: {
        kind: 'chapters',
        pipeline: [
          { type: 'http_request', method: 'GET', url: '{{url}}', saveAs: 'page' },
          { type: 'extract_html', sourceVar: 'page', itemSelector: 'ul.chapters li', saveAs: 'items' },
        ],
        itemsVar: 'items',
        reverseOrder: false,
        fields: {
          name: { selector: 'a', transforms: [{ op: 'trim' }] },
          url: { selector: 'a', attr: 'href', transforms: [{ op: 'prepend_base' }] },
          number: { selector: 'a', transforms: [{ op: 'extract_number' }] },
        },
      },
      content: {
        novel: {
          chapterPipeline: [{ type: 'http_request', method: 'GET', url: '{{url}}', saveAs: 'page' }],
          sourceVar: 'page',
          contentSelector: '#chapter-content',
          removeSelectors: ['.ads', 'script', '.watermark'],
          keepImages: true,
          outputFormat: 'clean_html',
        },
      },
    };
  }

  // Default: Anime (supports multi-server + external embed hosts + subtitles!)
  return {
    schemaVersion: 1,
    meta: {
      id: 'eu.kanade.tachiyomi.animeextension.en.customanime',
      name: 'Custom Anime',
      mediaType: 'anime',
      targetFormats: ['aniyomi_apk'],
      baseUrl: 'https://anime.example.com',
      lang: 'en',
      versionCode: 1,
      nsfw: false,
    },
    http: {
      defaultHeaders: { Referer: 'https://anime.example.com/' },
      rateLimitPerSecond: 2,
      timeoutSecs: 30,
      useWebviewSession: true,
    },
    feeds: {
      popular: {
        pipeline: [
          { type: 'http_request', method: 'GET', url: '{{baseUrl}}/popular?page={{page}}', saveAs: 'html' },
          { type: 'extract_html', sourceVar: 'html', itemSelector: 'div.anime-card', saveAs: 'items' },
        ],
        itemsVar: 'items',
        hasNextSelector: 'a.next',
        pagination: { type: 'page', start: 1, step: 1 },
        fields: {
          title: { selector: 'h3.title', transforms: [{ op: 'trim' }] },
          url: { selector: 'a', attr: 'href', transforms: [{ op: 'prepend_base' }] },
          cover: { selector: 'img', attr: 'data-src|src', transforms: [{ op: 'prepend_base' }] },
        },
      },
      latest: {
        pipeline: [
          { type: 'http_request', method: 'GET', url: '{{baseUrl}}/latest?page={{page}}', saveAs: 'html' },
          { type: 'extract_html', sourceVar: 'html', itemSelector: 'div.anime-card', saveAs: 'items' },
        ],
        itemsVar: 'items',
        hasNextSelector: 'a.next',
        pagination: { type: 'page', start: 1, step: 1 },
        fields: {
          title: { selector: 'h3.title', transforms: [{ op: 'trim' }] },
          url: { selector: 'a', attr: 'href', transforms: [{ op: 'prepend_base' }] },
          cover: { selector: 'img', attr: 'data-src|src', transforms: [{ op: 'prepend_base' }] },
        },
      },
      search: {
        pipeline: [
          { type: 'http_request', method: 'GET', url: '{{baseUrl}}/search?q={{urlEncodedQuery}}&page={{page}}', saveAs: 'html' },
          { type: 'extract_html', sourceVar: 'html', itemSelector: 'div.anime-card', saveAs: 'items' },
        ],
        itemsVar: 'items',
        pagination: { type: 'page', start: 1, step: 1 },
        fields: {
          title: { selector: 'h3.title', transforms: [{ op: 'trim' }] },
          url: { selector: 'a', attr: 'href', transforms: [{ op: 'prepend_base' }] },
          cover: { selector: 'img', attr: 'data-src|src', transforms: [{ op: 'prepend_base' }] },
        },
      },
    },
    details: {
      pipeline: [{ type: 'http_request', method: 'GET', url: '{{url}}', saveAs: 'page' }],
      sourceVar: 'page',
      fields: {
        title: { selector: 'h1.title', transforms: [{ op: 'trim' }] },
        cover: { selector: 'img.poster', attr: 'data-src|src', transforms: [{ op: 'prepend_base' }] },
        synopsis: { selector: '.synopsis p', all: true, joinWith: '\n\n', transforms: [{ op: 'trim' }] },
        genres: { selector: '.genres a', all: true, transforms: [{ op: 'trim' }] },
        status: { selector: '.status', transforms: [{ op: 'trim' }] },
        author: { selector: '.studio', transforms: [{ op: 'trim' }] },
      },
    },
    entries: {
      kind: 'episodes',
      pipeline: [
        { type: 'http_request', method: 'GET', url: '{{url}}', saveAs: 'page' },
        { type: 'extract_html', sourceVar: 'page', itemSelector: 'ul.episodes li', saveAs: 'items' },
      ],
      itemsVar: 'items',
      reverseOrder: true,
      fields: {
        name: { selector: 'a', transforms: [{ op: 'trim' }] },
        url: { selector: 'a', attr: 'href', transforms: [{ op: 'prepend_base' }] },
        number: { selector: 'a', transforms: [{ op: 'extract_number' }] },
      },
    },
    content: {
      anime: {
        serverPipeline: [
          { type: 'http_request', method: 'GET', url: '{{url}}', saveAs: 'ep_page' },
          { type: 'extract_html', sourceVar: 'ep_page', itemSelector: 'button.server-btn', saveAs: 'servers' },
        ],
        serversVar: 'servers',
        serverFields: {
          name: { selector: ':self', transforms: [{ op: 'trim' }] },
          url: { selector: ':self', attr: 'data-video|data-embed|data-src|data-url|src|href', transforms: [{ op: 'prepend_base' }] },
        },
        videoPipeline: [{ type: 'host_resolve', urlVar: 'serverUrl', saveAs: 'videos' }],
        videosVar: 'videos',
        videoFields: {
          url: { jsonPath: '$.url|$.file' },
          quality: { jsonPath: '$.quality|$.label' },
        },
        requiredHeaders: { Referer: 'https://anime.example.com/' },
        useHostPresets: true,
      },
    },
  };
}
