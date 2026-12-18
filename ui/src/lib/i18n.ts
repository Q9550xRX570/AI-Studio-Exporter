import type { AppLang, ExportFormat, ExportTheme } from './types';

export interface Translations {
  appName: string;
  importBackups: string;
  importFolder: string;
  batchExport: string;
  projects: string;
  conversations: string;
  history: string;
  libraryGroup: string;
  toolsGroup: string;
  settings: string;
  searchAllPlaceholder: string;
  findInConversation: string;
  emptyStateLine: string;
  emptyStateHint: string;
  runSettings: string;
  systemInstructions: string;
  temperature: string;
  thinkingLevel: string;
  tools: string;
  advancedSettings: string;
  mediaResolution: string;
  safetySettings: string;
  topP: string;
  topK: string;
  thinkingBudget: string;
  responseFormat: string;
  maxOutputTokens: string;
  tokensUnit: string;
  copyMarkdown: string;
  copied: string;
  copyTurnLink: string;
  rename: string;
  moveToProject: string;
  removeFromProject: string;
  exportConversation: string;
  exportProject: string;
  delete: string;
  confirmDeleteConv: string;
  confirmDeleteProject: string;
  newProject: string;
  projectNamePlaceholder: string;
  create: string;
  cancel: string;
  close: string;
  save: string;
  interfaceMode: string;
  theme: string;
  dark: string;
  light: string;
  language: string;
  sortRecent: string;
  sortName: string;
  noMatches: string;
  noConversationsYet: string;
  conversationsCount: string;
  exportFormat: string;
  exportTheme: string;
  outputLanguage: string;
  turnRange: string;
  turnRangeFrom: string;
  turnRangeTo: string;
  turnRangeHint: string;
  messagesFilter: string;
  roleAll: string;
  roleUserOnly: string;
  roleModelOnly: string;
  jsonStructure: string;
  jsonNormalizedPretty: string;
  jsonOriginalRaw: string;
  includeThoughts: string;
  includeRunSettings: string;
  includeMetadata: string;
  bundleAsZip: string;
  exportNow: string;
  expandAll: string;
  collapse: string;
  nextMatch: string;
  prevMatch: string;
  importingTitle: string;
  exportingTitle: string;
  dropOverlayTitle: string;
  dropOverlayHint: string;
  pressBackAgainToExit: string;
  toastSettingsLoadFailed: string;
  toastLibraryLoadFailed: string;
  toastImportFailed: string;
  toastImportedOne: string;
  toastImportedMany: string;
  toastDuplicatesSkipped: string;
  toastNoValidBackups: string;
  toastExportedTo: string;
  toastExportedCount: string;
  toastExportFailed: string;
  exportFormats: Record<ExportFormat, string>;
  exportThemes: Record<ExportTheme, string>;
  toolLabels: Record<string, string>;
  thinkingLevels: Record<string, string>;
  mediaResolutions: Record<string, string>;
  safetyLabels: Record<string, string>;
}

const EN: Translations = {
  appName: 'AI Studio Exporter',
  importBackups: 'Import Backups',
  importFolder: 'Import Folder',
  batchExport: 'Batch Export',
  projects: 'Projects',
  conversations: 'Conversations',
  history: 'History',
  libraryGroup: 'LIBRARY',
  toolsGroup: 'EXPORT',
  settings: 'Settings',
  searchAllPlaceholder: 'Search across all conversations...',
  findInConversation: 'Search this conversation',
  emptyStateLine: 'Pick a conversation to revisit',
  emptyStateHint: 'Import extensionless Google AI Studio JSON backups, folders, or .zip archives',
  runSettings: 'Run settings',
  systemInstructions: 'System instructions',
  temperature: 'Temperature',
  thinkingLevel: 'Thinking level',
  tools: 'Tools',
  advancedSettings: 'Advanced settings',
  mediaResolution: 'Media resolution',
  safetySettings: 'Safety settings',
  topP: 'Top P',
  topK: 'Top K',
  thinkingBudget: 'Thinking budget',
  responseFormat: 'Response format',
  maxOutputTokens: 'Output length',
  tokensUnit: 'tokens',
  copyMarkdown: 'Copy as Markdown',
  copied: 'Copied',
  copyTurnLink: 'Copy link to turn',
  rename: 'Rename',
  moveToProject: 'Move to project',
  removeFromProject: 'Remove from project',
  exportConversation: 'Export...',
  exportProject: 'Export project...',
  delete: 'Delete',
  confirmDeleteConv: 'Delete this conversation from your local library?',
  confirmDeleteProject: 'Delete this project? Conversations inside will return to the main list.',
  newProject: 'New project',
  projectNamePlaceholder: 'Project name',
  create: 'Create',
  cancel: 'Cancel',
  close: 'Close',
  save: 'Save',
  interfaceMode: 'Interface mode',
  theme: 'Theme',
  dark: 'Dark',
  light: 'Light',
  language: 'Language',
  sortRecent: 'Recent',
  sortName: 'Name',
  noMatches: 'No matches',
  noConversationsYet: 'No conversations imported yet',
  conversationsCount: '{count} conversations',
  exportFormat: 'Format',
  exportTheme: 'Document theme',
  outputLanguage: 'Output language',
  turnRange: 'Turn range',
  turnRangeFrom: 'From',
  turnRangeTo: 'To',
  turnRangeHint: 'Optional (1 – {max})',
  messagesFilter: 'Messages',
  roleAll: 'All',
  roleUserOnly: 'User only',
  roleModelOnly: 'Model only',
  jsonStructure: 'JSON structure',
  jsonNormalizedPretty: 'Normalized schema (pretty)',
  jsonOriginalRaw: 'Original Google AI Studio backup (.json)',
  includeThoughts: 'Include Thoughts',
  includeRunSettings: 'Include Run settings & system instructions',
  includeMetadata: 'Include timestamps & token counts',
  bundleAsZip: 'Bundle output into a single .zip archive',
  exportNow: 'Export',
  expandAll: 'Show more',
  collapse: 'Show less',
  nextMatch: 'Next match',
  prevMatch: 'Previous match',
  importingTitle: 'Importing...',
  exportingTitle: 'Exporting...',
  dropOverlayTitle: 'Drop AI Studio backups, folders, or .zip archives to import',
  dropOverlayHint: 'Extensionless JSON backups, .json files, folders, and Google Takeout .zip archives',
  pressBackAgainToExit: 'Press back again to exit',
  toastSettingsLoadFailed: 'Settings load failed: {error}',
  toastLibraryLoadFailed: 'Library load failed: {error}',
  toastImportFailed: 'Import failed: {error}',
  toastImportedOne: 'Imported 1 conversation',
  toastImportedMany: 'Imported {count} conversations',
  toastDuplicatesSkipped: 'Skipped {count} duplicate backup(s)',
  toastNoValidBackups: 'No valid AI Studio JSON backups found',
  toastExportedTo: 'Exported to {path}',
  toastExportedCount: 'Exported {count} conversation(s)',
  toastExportFailed: 'Export failed: {error}',
  exportFormats: {
    html: 'HTML (Offline Reader)',
    pdf: 'PDF (Vector Typst)',
    markdown: 'Markdown',
    txt: 'Plain Text',
    json: 'JSON',
    docx: 'Word Document',
    jsonl: 'JSON Lines (Dataset)',
    csv: 'CSV Table',
  },
  exportThemes: {
    antigravity_dark: 'Antigravity (Dark)',
    ai_studio_dark: 'AI Studio (Dark)',
    ai_studio_light: 'AI Studio (Light)',
    print_clean: 'Print Clean (White)',
  },
  toolLabels: {
    structured_outputs: 'Structured outputs',
    code_execution: 'Code execution',
    function_calling: 'Function calling',
    web_search: 'Grounding with Web Search',
    maps_grounding: 'Grounding with Maps',
    url_context: 'URL context',
  },
  thinkingLevels: {
    minimal: 'Minimal',
    low: 'Low',
    medium: 'Medium',
    high: 'High',
    off: 'Off',
    none: 'None',
  },
  mediaResolutions: {
    default: 'Default',
    unspecified: 'Default',
    low: 'Low',
    medium: 'Medium',
    high: 'High',
  },
  safetyLabels: {
    harassment: 'Harassment',
    hate_speech: 'Hate speech',
    sexually_explicit: 'Sexually explicit',
    dangerous_content: 'Dangerous content',
    civic_integrity: 'Civic integrity',
    off: 'Off',
    none: 'None',
    only_high: 'Block only high',
    medium_and_above: 'Block medium and above',
    low_and_above: 'Block low and above',
  },
};

const TR: Translations = {
  appName: 'AI Studio Exporter',
  importBackups: 'Yedekleri İçe Aktar',
  importFolder: 'Klasör İçe Aktar',
  batchExport: 'Toplu Dışa Aktar',
  projects: 'Projeler',
  conversations: 'Sohbetler',
  history: 'Geçmiş',
  libraryGroup: 'KÜTÜPHANE',
  toolsGroup: 'DIŞA AKTARIM',
  settings: 'Ayarlar',
  searchAllPlaceholder: 'Tüm sohbetlerde ara...',
  findInConversation: 'Bu sohbette ara',
  emptyStateLine: 'Tekrar incelemek için bir sohbet seçin',
  emptyStateHint: 'Uzantısız Google AI Studio JSON yedeklerini, klasörleri veya .zip arşivlerini içe aktarın',
  runSettings: 'Çalıştırma ayarları',
  systemInstructions: 'Sistem talimatları',
  temperature: 'Sıcaklık',
  thinkingLevel: 'Düşünme düzeyi',
  tools: 'Araçlar',
  advancedSettings: 'Gelişmiş ayarlar',
  mediaResolution: 'Medya çözünürlüğü',
  safetySettings: 'Güvenlik ayarları',
  topP: 'Top P',
  topK: 'Top K',
  thinkingBudget: 'Düşünme bütçesi',
  responseFormat: 'Yanıt biçimi',
  maxOutputTokens: 'Çıktı uzunluğu',
  tokensUnit: 'token',
  copyMarkdown: 'Markdown olarak kopyala',
  copied: 'Kopyalandı',
  copyTurnLink: 'Tur bağlantısını kopyala',
  rename: 'Yeniden adlandır',
  moveToProject: 'Projeye taşı',
  removeFromProject: 'Projeden çıkar',
  exportConversation: 'Dışa aktar...',
  exportProject: 'Projeyi dışa aktar...',
  delete: 'Sil',
  confirmDeleteConv: 'Bu sohbet yerel kütüphanenizden silinsin mi?',
  confirmDeleteProject: 'Bu proje silinsin mi? İçindeki sohbetler silinmez, ana listeye döner.',
  newProject: 'Yeni proje',
  projectNamePlaceholder: 'Proje adı',
  create: 'Oluştur',
  cancel: 'İptal',
  close: 'Kapat',
  save: 'Kaydet',
  interfaceMode: 'Arayüz modu',
  theme: 'Tema',
  dark: 'Koyu',
  light: 'Açık',
  language: 'Dil',
  sortRecent: 'En son',
  sortName: 'Ada göre',
  noMatches: 'Eşleşme yok',
  noConversationsYet: 'Henüz içe aktarılmış sohbet yok',
  conversationsCount: '{count} sohbet',
  exportFormat: 'Dosya biçimi',
  exportTheme: 'Belge teması',
  outputLanguage: 'Çıktı dili',
  turnRange: 'Tur aralığı',
  turnRangeFrom: 'Başlangıç',
  turnRangeTo: 'Bitiş',
  turnRangeHint: 'İsteğe bağlı (1 – {max})',
  messagesFilter: 'Mesajlar',
  roleAll: 'Tümü',
  roleUserOnly: 'Sadece Kullanıcı',
  roleModelOnly: 'Sadece Model',
  jsonStructure: 'JSON yapısı',
  jsonNormalizedPretty: 'Normalize şema (okunabilir)',
  jsonOriginalRaw: 'Orijinal Google AI Studio yedeği (.json)',
  includeThoughts: 'Düşünceleri dahil et',
  includeRunSettings: 'Çalıştırma ayarlarını ve sistem talimatlarını dahil et',
  includeMetadata: 'Zaman damgalarını ve token sayılarını dahil et',
  bundleAsZip: 'Çıktıyı tek bir .zip arşivinde topla',
  exportNow: 'Dışa Aktar',
  expandAll: 'Daha fazla göster',
  collapse: 'Daha az göster',
  nextMatch: 'Sonraki eşleşme',
  prevMatch: 'Önceki eşleşme',
  importingTitle: 'İçe aktarılıyor...',
  exportingTitle: 'Dışa aktarılıyor...',
  dropOverlayTitle: 'İçe aktarmak için AI Studio yedeklerini, klasörleri veya .zip arşivlerini bırakın',
  dropOverlayHint: 'Uzantısız JSON yedekleri, .json dosyaları, klasörler ve Google Takeout .zip arşivleri',
  pressBackAgainToExit: 'Çıkmak için tekrar basın',
  toastSettingsLoadFailed: 'Ayarlar yüklenemedi: {error}',
  toastLibraryLoadFailed: 'Kütüphane yüklenemedi: {error}',
  toastImportFailed: 'İçe aktarma başarısız: {error}',
  toastImportedOne: '1 sohbet içe aktarıldı',
  toastImportedMany: '{count} sohbet içe aktarıldı',
  toastDuplicatesSkipped: '{count} yinelenen yedek atlandı',
  toastNoValidBackups: 'Geçerli AI Studio JSON yedeği bulunamadı',
  toastExportedTo: 'Dışa aktarıldı: {path}',
  toastExportedCount: '{count} sohbet dışa aktarıldı',
  toastExportFailed: 'Dışa aktarma başarısız: {error}',
  exportFormats: {
    html: 'HTML (Çevrimdışı Okuyucu)',
    pdf: 'PDF (Vektör Typst)',
    markdown: 'Markdown',
    txt: 'Düz Metin',
    json: 'JSON',
    docx: 'Word Belgesi',
    jsonl: 'JSON Lines (Veri Seti)',
    csv: 'CSV Tablosu',
  },
  exportThemes: {
    antigravity_dark: 'Antigravity (Koyu)',
    ai_studio_dark: 'AI Studio (Koyu)',
    ai_studio_light: 'AI Studio (Açık)',
    print_clean: 'Temiz Baskı (Beyaz)',
  },
  toolLabels: {
    structured_outputs: 'Yapılandırılmış çıktılar',
    code_execution: 'Kod çalıştırma',
    function_calling: 'Fonksiyon çağırma',
    web_search: 'Web Araması ile temellendirme',
    maps_grounding: 'Haritalar ile temellendirme',
    url_context: 'URL bağlamı',
  },
  thinkingLevels: {
    minimal: 'Minimal',
    low: 'Düşük',
    medium: 'Orta',
    high: 'Yüksek',
    off: 'Kapalı',
    none: 'Yok',
  },
  mediaResolutions: {
    default: 'Varsayılan',
    unspecified: 'Varsayılan',
    low: 'Düşük',
    medium: 'Orta',
    high: 'Yüksek',
  },
  safetyLabels: {
    harassment: 'Taciz',
    hate_speech: 'Nefret söylemi',
    sexually_explicit: 'Cinsel içerik',
    dangerous_content: 'Tehlikeli içerik',
    civic_integrity: 'Toplumsal bütünlük',
    off: 'Kapalı',
    none: 'Yok',
    only_high: 'Yalnızca yüksek',
    medium_and_above: 'Orta ve üzeri',
    low_and_above: 'Düşük ve üzeri',
  },
};

export function formatMessage(
  template: string,
  params: Record<string, string | number>,
): string {
  return template.replace(/\{(\w+)\}/g, (_, key: string) =>
    key in params ? String(params[key]) : `{${key}}`,
  );
}

function normalizeLookupKey(raw: string): string {
  return raw
    .trim()
    .toLowerCase()
    .replace(/^(harm_category_|block_|thinking_level_|thinking_|media_resolution_)/, '')
    .replace(/[\s-]+/g, '_');
}

export function translateToolLabel(t: Translations, key: string, fallback: string): string {
  return t.toolLabels[key] ?? fallback;
}

export function translateThinkingLevel(t: Translations, raw: string): string {
  const key = normalizeLookupKey(raw);
  return t.thinkingLevels[key] ?? raw;
}

export function translateMediaResolution(t: Translations, raw: string): string {
  const key = normalizeLookupKey(raw);
  return t.mediaResolutions[key] ?? raw;
}

export function translateSafetyLabel(t: Translations, raw: string): string {
  const key = normalizeLookupKey(raw);
  return t.safetyLabels[key] ?? raw;
}

export function getTranslations(lang: AppLang): Translations {
  return lang === 'tr' ? TR : EN;
}
