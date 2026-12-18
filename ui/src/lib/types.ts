export type UiMode = 'antigravity' | 'ai_studio';
export type AiStudioTheme = 'dark' | 'light';
export type AppLang = 'en' | 'tr';
export type SortOrder = 'recent' | 'name';
export type TurnRole = 'user' | 'model';
export type ExportFormat = 'html' | 'pdf' | 'markdown' | 'txt' | 'json' | 'docx' | 'jsonl' | 'csv';
export type ExportTheme = 'antigravity_dark' | 'ai_studio_dark' | 'ai_studio_light' | 'print_clean';
export type JsonExportVariant = 'normalized_pretty' | 'original_raw';
export type ExportLanguage = 'en' | 'tr';
export type ExportRoleFilter = 'all' | 'user' | 'model';

export interface ImportProgress {
  current_file: string;
  processed: number;
  total: number | null;
  imported: number;
  skipped: number;
}

export interface ExportProgress {
  current_title: string;
  completed: number;
  total: number;
}

export interface ActiveProgressState {
  kind: 'import' | 'export';
  label: string;
  current: number;
  total: number | null;
}

export interface ExportPreferences {
  format: ExportFormat;
  include_thoughts: boolean;
  include_run_settings: boolean;
  include_timestamps_and_tokens: boolean;
  json_variant: JsonExportVariant;
  language: ExportLanguage | null;
}

export interface ConversationListItem {
  id: string;
  project_id: string | null;
  title: string;
  model_id: string | null;
  total_tokens: number | null;
  turn_count: number;
  updated_at: string | null;
  imported_at: string;
}

export interface ProjectSummary {
  id: string;
  name: string;
  created_at: string;
  conversations: ConversationListItem[];
}

export interface SidebarSnapshot {
  projects: ProjectSummary[];
  ungrouped_conversations: ConversationListItem[];
  total_conversations: number;
}

export interface ToolState {
  key: string;
  label: string;
  enabled: boolean;
}

export interface SafetySetting {
  category: string;
  threshold: string;
}

export interface NormalizedRunSettings {
  model: string | null;
  model_display_name: string | null;
  temperature: number | null;
  top_p: number | null;
  top_k: number | null;
  max_output_tokens: number | null;
  thinking_level: string | null;
  thinking_budget: number | null;
  response_mime_type: string | null;
  media_resolution: string | null;
  tools: ToolState[];
  safety_settings: SafetySetting[];
}

export interface TurnRailTick {
  turn_index: number;
  role: TurnRole;
  estimated_height: number;
}

export interface ConversationMeta {
  id: string;
  project_id: string | null;
  title: string;
  model_id: string | null;
  model_display_name: string | null;
  total_tokens: number | null;
  turn_count: number;
  created_at: string | null;
  updated_at: string | null;
  system_instruction: string | null;
  run_settings: NormalizedRunSettings | null;
  rail_ticks: TurnRailTick[];
}

export interface ThoughtSectionVm {
  label: string;
  collapsed_by_default: boolean;
  html: string;
  plain_text: string;
}

export interface GroundingSource {
  title: string;
  uri: string;
  reference_number: number | null;
}

export type MappedBlockVm =
  | { kind: 'markdown_html'; html: string; plain_text: string }
  | {
      kind: 'code_execution';
      title: string;
      language: string | null;
      code_html: string;
      output_text: string | null;
      outcome: string | null;
    }
  | {
      kind: 'tool_call';
      name: string;
      args_json: string | null;
      response_json: string | null;
    }
  | {
      kind: 'attachment';
      attachment_type: string;
      label: string;
      mime_type: string | null;
    }
  | {
      kind: 'grounding_sources';
      queries: string[];
      sources: GroundingSource[];
    };

export interface MappedTurnVm {
  turn_index: number;
  role: TurnRole;
  mode: UiMode;
  thought: ThoughtSectionVm | null;
  blocks: MappedBlockVm[];
  timestamp: string | null;
  token_count: number | null;
  estimated_height: number;
}

export interface GlobalSearchHit {
  conversation_id: string;
  title: string;
  turn_index: number;
  snippet: string;
  updated_at: string | null;
}

export interface TurnMatchLocation {
  turn_index: number;
  match_index_in_turn: number;
}

export interface ConversationFindResult {
  query: string;
  total_matches: number;
  matches: TurnMatchLocation[];
}

export interface ImportSummary {
  imported: number;
  duplicates_skipped: number;
  ignored_non_backups: number;
  errors: string[];
  imported_ids: string[];
}

export interface ExportOptions {
  format: ExportFormat;
  theme: ExportTheme;
  include_thoughts: boolean;
  include_run_settings: boolean;
  include_timestamps_and_tokens: boolean;
  json_variant: JsonExportVariant;
  language: ExportLanguage;
  role_filter: ExportRoleFilter;
  turn_start: number | null;
  turn_end: number | null;
}

export interface BatchExportResult {
  exported_count: number;
  output_paths: string[];
  errors: string[];
}
