import type { AppLang } from './types';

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
  exportFormat: string;
  exportTheme: string;
  includeThoughts: string;
  includeRunSettings: string;
  includeMetadata: string;
  bundleAsZip: string;
  exportNow: string;
  expandAll: string;
  collapse: string;
  nextMatch: string;
  prevMatch: string;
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
  exportFormat: 'Format',
  exportTheme: 'Document theme',
  includeThoughts: 'Include Thoughts',
  includeRunSettings: 'Include Run settings & system instructions',
  includeMetadata: 'Include timestamps & token counts',
  bundleAsZip: 'Bundle output into a single .zip archive',
  exportNow: 'Export',
  expandAll: 'Show more',
  collapse: 'Show less',
  nextMatch: 'Next match',
  prevMatch: 'Previous match',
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
  exportFormat: 'Dosya biçimi',
  exportTheme: 'Belge teması',
  includeThoughts: 'Düşünceleri dahil et',
  includeRunSettings: 'Çalıştırma ayarlarını ve sistem talimatlarını dahil et',
  includeMetadata: 'Zaman damgalarını ve token sayılarını dahil et',
  bundleAsZip: 'Çıktıyı tek bir .zip arşivinde topla',
  exportNow: 'Dışa Aktar',
  expandAll: 'Daha fazla göster',
  collapse: 'Daha az göster',
  nextMatch: 'Sonraki eşleşme',
  prevMatch: 'Önceki eşleşme',
};

export function getTranslations(lang: AppLang): Translations {
  return lang === 'tr' ? TR : EN;
}
