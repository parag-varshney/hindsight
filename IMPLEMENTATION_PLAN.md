# Hindsight - Implementation Plan

## Phase 0: Source Code Audit - COMPLETED

### Current Architecture Summary

**Windows:**
- Main window: 800x600, resizable, visible, with decorations
- Overlay window: 400x600, fixed size, transparent, always-on-top, frameless, hidden by default

**Core Features:**
- Screen capture via `screenshots` crate (primary screen only)
- OCR: Stub implementation (Tesseract disabled)
- AI: OpenAI GPT-4o (non-streaming)
- Config: `tauri-plugin-store` with age encryption
- Window invisibility: macOS `NSWindowSharingType::None`, Windows `WDA_EXCLUDEFROMCAPTURE`
- Tray: Basic (Toggle Overlay, Settings, Quit)
- Global shortcuts: Ctrl+M (MCQ), Ctrl+D (DSA), Ctrl+B (Behavioral)
- Frontend: React 18 + TypeScript + Vite + Tailwind + Zustand

### Key Issues Identified

1. **Main window** - Not compact (800x600), resizable, minimizable, not suitable for production
2. **Two windows** - Main + Overlay, should consolidate to single compact window
3. **Screen sharing evasion** - Current code explicitly implements `NSWindowSharingType::None` and `WDA_EXCLUDEFROMCAPTURE` - MUST BE REMOVED per requirements
4. **No background-first architecture** - No CLI, no background lifecycle, no IPC
5. **No single-instance management** - Multiple instances possible
6. **OCR is stub** - Returns placeholder text
6. **AI streaming not implemented** - Non-blocking streaming needed
7. **Secret management** - Uses file-based store with age encryption, should use native credential managers
8. **No CLI** - Missing `hindsight start|show|hide|toggle|status|stop|logs|autostart` commands
9. **No background lifecycle** - Closing window terminates app
10. **macOS** - Not configured as background agent (LSUIElement)
11. **Settings** - Separate modal window, should be view inside main window
11. **Tray** - Basic, needs enhanced menu
12. **Frontend** - Main window is development UI, not production layout

---

## Implementation Plan

### Phase 1: Window Management (HIGH PRIORITY)
- [ ] Consolidate to single compact window (~420x600)
- [ ] Fixed size, non-resizable, non-maximizable, non-fullscreen, non-minimizable
- [ ] Window bounds preservation with screen-bound validation
- [ ] Always-on-top only when visible
- [ ] Start hidden in background mode
- [ ] Reliable show/hide/toggle commands
- [ ] Window close = hide, not quit
- [ ] Explicit Quit terminates app
- [ ] Settings as view inside main window
- [ ] Persist window position

### Phase 2: Background Application Architecture (HIGH PRIORITY)
- [ ] Create `src-tauri/src/lifecycle/` module
  - `mod.rs`, `process.rs`, `ipc.rs`, `commands.rs`, `autostart.rs`, `logs.rs`
- [ ] Implement CLI commands via clap:
  - `hindsight start` - detached background process
  - `hindsight show/hide/toggle` - window control
  - `hindsight status` - PID, version, state
  - `hindsight stop` - graceful shutdown
  - `hindsight logs` - display/tail logs
  - `hindsight autostart enable/disable/status`
- [ ] Background lifecycle manager
- [ ] Secure local IPC (Unix sockets / named pipes)
- [ ] Request timeouts, error handling
- [ ] Stale socket/process cleanup

### Phase 3: Single Instance Management (HIGH PRIORITY)
- [ ] Integrate `tauri-plugin-single-instance` v2
- [ ] Prevent duplicate processes
- [ ] Second invocation → notify existing process
- [ ] Handle crashes and stale state

### Phase 4: Platform Integration (HIGH PRIORITY)
- [ ] **macOS**: LSUIElement=true (no Dock), menu-bar status item
- [ ] **Windows**: GUI subsystem, notification-area tray
- [ ] **Linux**: System tray (X11/Wayland)
- [ ] **REMOVE** all screen-sharing evasion code (`NSWindowSharingType::None`, `WDA_EXCLUDEFROMCAPTURE`)

### Phase 5: Tray Management
- [ ] Centralized tray manager
- [ ] Menu: Open, Show/Hide, Settings, Capture, Pause/Resume, Status, Quit
- [ ] Tray state reflects app state
- [ ] No duplicate tray icons

### Phase 6: Capture & OCR Pipeline
- [ ] Real OCR implementation
  - macOS: Apple Vision (VNRecognizeTextRequest)
  - Fallback: Tesseract
- [ ] User-selected capture region
- [ ] Screen recording permission handling
- [ ] Capture active indicator
- [ ] Duplicate question detection
- [ ] Debounced OCR results
- [ ] In-memory screenshots, no retention unless requested

### Phase 7: AI Engine
- [ ] Provider abstraction (OpenAI, Anthropic, local)
- [ ] Streaming responses with partial tokens
- [ ] Request cancellation
- [ ] Timeouts, bounded retries
- [ ] Configurable system prompts per mode
- [ ] Context-aware follow-ups
- [ ] Token usage/latency metrics

### Phase 8: Secret Management
- [ ] Native credential managers
  - macOS: Keychain (keyring crate)
  - Windows: Credential Manager
  - Linux: Secret Service (libsecret)
- [ ] API keys never in logs/console
- [ ] Secure add/update/delete

### Phase 9: Frontend Refactor
- [ ] Single compact window layout
- [ ] Settings as view (not separate window)
- [ ] Streaming response rendering
- [ ] Status indicators
- [ ] Keyboard navigation
- [ ] Loading/error states

### Phase 10: Observability & Security
- [ ] Structured logging (tracing)
- [ ] Log rotation/retention
- [ ] Never log: API keys, screenshots, sensitive OCR text
- [ ] Tauri capability audit
- [ ] Sanitize Markdown rendering

### Phase 11: Testing
- [ ] Unit tests: lifecycle, IPC, OCR parsing, question detection, AI parsing
- [ ] Integration tests: single instance, window show/hide, shutdown
- [ ] Duplicate instance prevention tests

### Phase 12: Build & Distribution
- [ ] macOS: .app, DMG, LSUIElement
- [ ] Windows: MSI/NSIS, background CLI
- [ ] Linux: AppImage, tray
- [ ] PATH installation scripts

### Phase 13: Developer Experience
- [ ] npm scripts: dev, build, typecheck, test, tauri:build
- [ ] Documentation: README, ARCHITECTURE, CLI_USAGE, PLATFORM_SUPPORT

---

## Immediate Next Steps (Phase 1)

1. **Remove screen-sharing evasion code** from macOS/Windows platform modules
2. **Update tauri.conf.json** - Single compact window config
3. **Update window_manager.rs** - Single window management
4. **Update lib.rs** - Remove overlay window, single window setup
5. **Update frontend** - Single window layout with settings view
6. **Update tauri.conf.json** - macOS LSUIElement
7. **Add tauri-plugin-single-instance**
8. **Create lifecycle module structure**