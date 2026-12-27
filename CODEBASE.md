# CODEBASE.md: dubstrip Semantic Digest

> **Notice**: AI-optimized semantic index. Do not write narrative prose. Keep token density high.

## 1. System Topology & Data Flow
```text
Entrypoint ──> CLI/Parser ──> Domain Logic ──> Infra/IO
```

## 2. Global Constraints & Architecture Patterns
- **Primary Language**: Rust 2021 edition
- **Architectural Paradigm**: Role-based (domain/, infra/, api/cli/, tui/)
- **Hard Constraints**: <400 lines/file, <60 lines/fn, zero production unwrap(), 0 warnings.
- **Target Distribution**: Linux x86_64 standalone binary

## 3. Module & Interface Skeleton

### `src/ai/omdb.rs` (Role: general, Lines: 88)
- **Responsibility**: Core general logic in src/ai/omdb.rs
- **Imports**: use super :: { normalize_lang_code , FilmOrigin } , use std :: fs , use std :: path :: PathBuf 
- **Public Functions & Signatures**:
  ```rust
  fn search_local_jellyfin_cache (title : & str , year : Option < u32 > , stream_langs : & [String] ,) -> Option < FilmOrigin >
  ```

### `src/ai/wikipedia.rs` (Role: general, Lines: 141)
- **Responsibility**: Core general logic in src/ai/wikipedia.rs
- **Imports**: use super :: { normalize_lang_code , FilmOrigin } , use std :: time :: Duration 
- **Public Functions & Signatures**:
  ```rust
  fn query_wikipedia_film_origin (title : & str , year : Option < u32 > , stream_langs : & [String] ,) -> Option < FilmOrigin >
  ```

### `src/ai.rs` (Role: general, Lines: 260)
- **Responsibility**: Core general logic in src/ai.rs
- **Imports**: use anyhow :: Result , use regex :: Regex , use std :: path :: Path 
- **Types & Enums**:
  ```rust
  pub struct FilmOrigin
  ```
- **Public Functions & Signatures**:
  ```rust
  fn is_confident (& self) -> bool
  fn force_japanese (origin : FilmOrigin , streams : & [String]) -> FilmOrigin
  fn normalize_lang_code (code : & str) -> & 'static str
  fn resolve_film_origin (path : & Path , stream_langs : & [String] , interactive : bool ,) -> Result < FilmOrigin >
  fn parse_title_and_year (path : & Path) -> (String , Option < u32 >)
  ```

### `src/config.rs` (Role: general, Lines: 288)
- **Responsibility**: Core general logic in src/config.rs
- **Imports**: use anyhow :: { Context , Result } , use colored :: Colorize , use serde :: { Deserialize , Serialize } , use std :: fs , use std :: io :: { self , BufRead , IsTerminal , Write } , use std :: path :: { Path , PathBuf } 
- **Types & Enums**:
  ```rust
  pub struct DubstripConfig
  ```
- **Public Functions & Signatures**:
  ```rust
  fn config_path () -> Result < PathBuf >
  fn load_config () -> DubstripConfig
  fn save_config (config : & DubstripConfig) -> Result < () >
  fn is_deepseek_enabled () -> bool
  fn get_deepseek_url () -> String
  fn get_deepseek_model () -> String
  fn get_deepseek_key () -> String
  fn get_gemini_model () -> String
  fn get_or_prompt_gemini_key (interactive : bool) -> Option < String >
  ```

### `src/decide.rs` (Role: general, Lines: 172)
- **Responsibility**: Core general logic in src/decide.rs
- **Imports**: use crate :: ai :: { normalize_lang_code , FilmOrigin } , use crate :: probe :: MediaInfo , use crate :: ui :: { Action , TrackDecision } 
- **Public Functions & Signatures**:
  ```rust
  fn evaluate_audio_streams (media : & MediaInfo , origin : & FilmOrigin) -> Vec < TrackDecision >
  ```

### `src/gemini.rs` (Role: general, Lines: 246)
- **Responsibility**: Core general logic in src/gemini.rs
- **Imports**: use crate :: ai :: { normalize_lang_code , FilmOrigin } , use anyhow :: Result , use reqwest :: blocking :: Client , use serde_json :: json , use std :: thread , use std :: time :: Duration 
- **Public Functions & Signatures**:
  ```rust
  fn query_ai_film_origin (title : & str , year : Option < u32 > , streams : & [String] , raw_filename : & str , gemini_api_key : Option < & str > ,) -> Result < FilmOrigin >
  fn query_deepseek_film_origin (title : & str , year : Option < u32 > , streams : & [String] , raw_filename : & str ,) -> Result < FilmOrigin >
  fn query_gemini_film_origin (title : & str , year : Option < u32 > , streams : & [String] , raw_filename : & str , api_key : & str ,) -> Result < FilmOrigin >
  ```

### `src/main.rs` (Role: general, Lines: 386)
- **Responsibility**: Core general logic in src/main.rs
- **Imports**: use anyhow :: Result , use clap :: { Parser , Subcommand } , use colored :: Colorize , use std :: path :: { Path , PathBuf } 

### `src/notify.rs` (Role: general, Lines: 151)
- **Responsibility**: Core general logic in src/notify.rs
- **Imports**: use crate :: remux :: format_bytes , use crate :: ui :: { Action , TrackDecision } , use anyhow :: Result , use std :: path :: { Path , PathBuf } , use std :: process :: Command 
- **Types & Enums**:
  ```rust
  pub struct AudioStripNotification
  ```
- **Public Functions & Signatures**:
  ```rust
  fn format_track_summaries (decisions : & [TrackDecision]) -> (String , String)
  fn notify_strip (title : & str , origin_desc : & str , decisions : & [TrackDecision] , orig_size : u64 , saved : u64 , quiet : bool ,)
  fn notify_preserved_multi (title : & str , origin_desc : & str , decisions : & [TrackDecision] , file_size : u64 , quiet : bool ,)
  fn notify_batch_summary (files : usize , tracks : usize , reclaimed : u64 , quiet : bool)
  fn send_strip_notification (notif : & AudioStripNotification) -> Result < () >
  ```

### `src/probe.rs` (Role: general, Lines: 151)
- **Responsibility**: Core general logic in src/probe.rs
- **Imports**: use anyhow :: { bail , Context , Result } , use serde :: Deserialize , use std :: fs , use std :: path :: { Path , PathBuf } , use std :: process :: Command 
- **Types & Enums**:
  ```rust
  pub struct MediaInfo
  pub struct AudioStream
  ```
- **Public Functions & Signatures**:
  ```rust
  fn is_und (& self) -> bool
  fn channel_layout_label (& self) -> & 'static str
  fn probe_file (path : & Path) -> Result < MediaInfo >
  ```

### `src/remux.rs` (Role: general, Lines: 87)
- **Responsibility**: Core general logic in src/remux.rs
- **Imports**: use anyhow :: { bail , Context , Result } , use std :: fs , use std :: path :: Path , use std :: process :: Command 
- **Public Functions & Signatures**:
  ```rust
  fn remux_lossless (path : & Path , keep_audio_indices : & [u32]) -> Result < u64 >
  fn format_bytes (bytes : u64) -> String
  ```

### `src/safety.rs` (Role: general, Lines: 127)
- **Responsibility**: Core general logic in src/safety.rs
- **Imports**: use anyhow :: { Context , Result } , use std :: fs , use std :: path :: Path , use std :: process :: Command , use std :: time :: { Duration , SystemTime } 
- **Public Functions & Signatures**:
  ```rust
  fn is_file_safe_and_complete (path : & Path , bypass_quiescence : bool) -> Result < bool >
  fn passes_name_and_path_check (path : & Path) -> bool
  fn is_file_actively_locked (path : & Path) -> Result < bool >
  fn passes_quiescence_window (path : & Path) -> Result < bool >
  fn passes_container_index_probe (path : & Path) -> bool
  ```

### `src/self_update/json.rs` (Role: general, Lines: 108)
- **Responsibility**: Core general logic in src/self_update/json.rs

### `src/self_update/tests.rs` (Role: general, Lines: 82)
- **Responsibility**: Core general logic in src/self_update/tests.rs
- **Imports**: use super :: * 

### `src/self_update.rs` (Role: general, Lines: 370)
- **Responsibility**: Core general logic in src/self_update.rs
- **Imports**: use std :: env , use std :: fs , use std :: io :: { self , IsTerminal , Write } , use std :: path :: { Path , PathBuf } , use std :: process :: Command , use std :: sync :: mpsc :: { self , Receiver } , use std :: thread , use std :: time :: { SystemTime , UNIX_EPOCH } , use json :: { extract_assets , extract_json_bool , extract_json_string , extract_json_u64 } 
- **Types & Enums**:
  ```rust
  pub struct UpdateState
  pub struct ReleaseInfo
  ```
- **Public Functions & Signatures**:
  ```rust
  fn current_version () -> & 'static str
  fn parse_semver (raw : & str) -> Option < (u64 , u64 , u64) >
  fn is_newer_version (current : & str , candidate : & str) -> bool
  fn update_state_path () -> PathBuf
  fn load_update_state (path : & Path) -> UpdateState
  fn save_update_state (path : & Path , state : & UpdateState) -> Result < () , String >
  fn should_check_for_update (state : & UpdateState , now : u64) -> bool
  fn parse_release_json (raw : & str , os : & str , arch : & str) -> Result < ReleaseInfo , String >
  fn fetch_latest_release () -> Result < ReleaseInfo , String >
  fn check_update_if_due () -> Option < ReleaseInfo >
  fn spawn_background_check () -> Option < Receiver < ReleaseInfo > >
  fn report_if_ready (rx : Option < Receiver < ReleaseInfo > >)
  fn install_release_to (release : & ReleaseInfo , target_exe : & Path) -> Result < () , String >
  fn run_update_cli (auto_yes : bool) -> Result < () , String >
  ```

### `src/sweep.rs` (Role: general, Lines: 183)
- **Responsibility**: Core general logic in src/sweep.rs
- **Imports**: use anyhow :: Result , use colored :: Colorize , use std :: path :: { Path , PathBuf } , use crate :: ai , use crate :: decide , use crate :: notify , use crate :: probe , use crate :: remux , use crate :: ui 
- **Public Functions & Signatures**:
  ```rust
  fn handle_sweep (dir : & Path , auto : bool , dry_run : bool , quiet : bool , anime : bool) -> Result < () >
  ```

### `src/ui.rs` (Role: tui, Lines: 190)
- **Responsibility**: Core tui logic in src/ui.rs
- **Imports**: use anyhow :: { bail , Result } , use colored :: Colorize , use std :: io :: { self , BufRead , Write } , use crate :: ai :: FilmOrigin , use crate :: probe :: MediaInfo , use crate :: remux :: format_bytes 
- **Types & Enums**:
  ```rust
  pub enum Action
  pub struct TrackDecision
  ```
- **Public Functions & Signatures**:
  ```rust
  fn render_inspection_table (media : & MediaInfo , origin : & FilmOrigin , decisions : & [TrackDecision] ,)
  fn prompt_confirmation (decisions : & [TrackDecision] , auto_yes : bool) -> Result < Vec < u32 > >
  ```

## 4. Execution Lifecycle Trace
1. **Startup**: Entrypoint parses CLI flags & dispatches command.
2. **Execution**: Core domain logic processes inputs and evaluates rules.
3. **Persistence / I/O**: Domain logic calls infra for disk/terminal I/O.
4. **Exit**: Graceful termination with standard exit codes.

## 5. Build, Test & Lint Gates (Not Runtime Verification)
```bash
cargo build --release --target x86_64-unknown-linux-gnu
cargo test --all-targets
cargo clippy --all-targets -- -D warnings && cargo fmt --check
# Gates only; verify changed behavior by running the app/binary/UI.
```
