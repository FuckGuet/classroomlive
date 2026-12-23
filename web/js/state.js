'use strict';

export const state = {
  session: { logged_in: false, username: '', jwt: '', saved_at: '' },
  dataDir: 'data',
  rawSettings: null,
  activeView: 'courses',
  theme: 'dark',
  sidebarCollapsed: false,

  courses: {
    list: [],
    quantums: [],
    stateFilter: 'all', // all | live | ready | generating | upcoming | ended
    quantumFilter: 'all',
    loading: false,
    loaded: false,
    date: '',
  },

  my: {
    list: [],
    mode: 'week', // week | list
    weekMap: null,
    monday: null,
    loading: false,
  },

  replays: {
    list: [],
    totalAll: 0,
    stateFilter: 'all', // all | ready | generating | ended
    loading: false,
    loaded: false,
    date: '',
  },

  rooms: {
    items: [],
    page: 1,
    pages: 1,
    total: 0,
    live: 0,
    query: '',
    onlyLive: false,
    loading: false,
    loaded: false,
  },

  tasks: {
    list: [],
    filter: 'all', // all | running | done | failed
    pollTimer: null,
    badgeTimer: null,
    expandedLogs: new Set(),
    loading: false,
  },

  player: {
    open: false,
    course: null,
    cameras: [],
    cameraKey: null,
    mode: 'live',
    state: '',
    isRoom: false,
    isLocal: false,
    activeTab: 'asr', // asr | ppt | subs
    asrSegments: [],
    asrQuery: '',
    asrLoadedSid: '',
    pptItems: [],
    pptIndex: -1,
    pptLoadedSid: '',
    localSegments: [],
  },

  browserPolling: false,
  browserPollTimer: null,
};
