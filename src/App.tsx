import { useEffect, useState } from 'react'
import { BrowserRouter, Routes, Route, Navigate } from 'react-router-dom'
import { OverlayWindow } from './components/OverlayWindow'
import { SettingsWindow } from './components/SettingsWindow'
import { useStore, useOverlayStore } from './store'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import './pages/Overlay'

function MainApp() {
  const [isOverlayVisible, setIsOverlayVisible] = useState(false)
  const [isSettingsOpen, setIsSettingsOpen] = useState(false)
  const { setApiKey, setModel, apiKey, model } = useStore()
  const { setVisible: setOverlayVisible } = useOverlayStore()

  useEffect(() => {
    // Load stored config
    invoke('load_config').then((config: any) => {
      if (config.api_key) setApiKey(config.api_key)
      if (config.model) setModel(config.model)
    })

    // Listen for overlay toggle from tray/menu
    const unlistenToggle = listen('toggle-overlay', () => {
      setIsOverlayVisible(prev => {
        const next = !prev
        setOverlayVisible(next)
        return next
      })
    })

    // Listen for capture hotkeys
    const unlistenMcq = listen('capture-mcq', () => invoke('capture_and_analyze', { mode: 'mcq' }))
    const unlistenDsa = listen('capture-dsa', () => invoke('capture_and_analyze', { mode: 'dsa' }))
    const unlistenBehavioral = listen('capture-behavioral', () => invoke('capture_and_analyze', { mode: 'behavioral' }))

    return () => {
      unlistenToggle.then(fn => fn())
      unlistenMcq.then(fn => fn())
      unlistenDsa.then(fn => fn())
      unlistenBehavioral.then(fn => fn())
    }
  }, [setApiKey, setModel, setOverlayVisible])

  const handleCapture = async (mode: 'mcq' | 'dsa' | 'behavioral') => {
    if (!apiKey) {
      alert('Please configure your OpenAI API key in Settings first')
      setIsSettingsOpen(true)
      return
    }
    await invoke('capture_and_analyze', { mode })
  }

  return (
    <div className="min-h-screen bg-background">
      {/* Settings Window (normal, visible window) */}
      {isSettingsOpen && (
        <SettingsWindow
          onClose={() => setIsSettingsOpen(false)}
          apiKey={apiKey}
          model={model}
          onApiKeyChange={setApiKey}
          onModelChange={setModel}
        />
      )}

      {/* Overlay Window Content - rendered in the overlay window */}
      {/* The actual window is created by Tauri, this is just for the main window */}

      {/* Main UI - only visible during development */}
      <main className="container mx-auto px-4 py-16">
        <div className="max-w-3xl mx-auto text-center">
          <h1 className="text-4xl font-bold tracking-tight mb-4">Hindsight</h1>
          <p className="text-muted-foreground text-lg mb-8">
            AI Interview Assistant — Invisible to screen sharing
          </p>

          <div className="grid gap-4 md:grid-cols-3 mb-8">
            <HotkeyCard
              title="MCQ Questions"
              shortcut="Ctrl + M"
              description="Multiple choice questions — identifies options, gives correct answer with explanation"
              onClick={() => handleCapture('mcq')}
            />
            <HotkeyCard
              title="DSA / Algorithmic"
              shortcut="Ctrl + D"
              description="Coding problems — optimal solution, complexity analysis, clean code"
              onClick={() => handleCapture('dsa')}
            />
            <HotkeyCard
              title="Behavioral"
              shortcut="Ctrl + B"
              description="Behavioral questions — STAR format answers, key talking points"
              onClick={() => handleCapture('behavioral')}
            />
          </div>

          <div className="space-y-4 text-left border rounded-lg p-6 bg-muted/50">
            <h3 className="font-semibold">Status</h3>
            <div className="flex items-center gap-2 text-sm text-muted-foreground">
              <span className="w-2 h-2 rounded-full bg-green-500"></span>
              <span>Overlay window: <strong>{isOverlayVisible ? 'Active' : 'Inactive'}</strong></span>
            </div>
            <div className="flex items-center gap-2 text-sm text-muted-foreground">
              <span className="w-2 h-2 rounded-full bg-green-500"></span>
              <span>Screen sharing invisibility: <strong>Enabled</strong></span>
            </div>
            <div className="flex items-center gap-2 text-sm text-muted-foreground">
              <span className={`w-2 h-2 rounded-full bg-${apiKey ? 'green' : 'yellow'}-500`}></span>
              <span>OpenAI API: <strong>{apiKey ? 'Configured' : 'Not configured'}</strong></span>
            </div>
          </div>

          <div className="mt-8 flex gap-4 justify-center">
            <button
              onClick={() => setIsOverlayVisible(!isOverlayVisible)}
              className="px-6 py-2 bg-primary text-primary-foreground rounded-lg hover:opacity-90 transition"
            >
              {isOverlayVisible ? 'Hide Overlay' : 'Show Overlay'}
            </button>
            <button
              onClick={() => setIsSettingsOpen(true)}
              className="px-6 py-2 border rounded-lg hover:bg-accent transition"
            >
              Settings
            </button>
          </div>
        </div>
      </main>
    </div>
  )
}

function HotkeyCard({
  title,
  shortcut,
  description,
  onClick,
}: {
  title: string
  shortcut: string
  description: string
  onClick: () => void
}) {
  return (
    <button
      onClick={onClick}
      className="p-4 border rounded-lg hover:bg-accent transition text-left group"
    >
      <div className="flex items-baseline gap-2 mb-2">
        <h4 className="font-semibold">{title}</h4>
        <kbd className="px-2 py-0.5 bg-muted rounded text-xs font-mono">
          {shortcut}
        </kbd>
      </div>
      <p className="text-sm text-muted-foreground">{description}</p>
    </button>
  )
}

// Overlay page component (loaded at /overlay route)
function OverlayPage() {
  return <OverlayWindow onClose={() => {}} />
}

export default function App() {
  return (
    <BrowserRouter>
      <Routes>
        <Route path="/" element={<MainApp />} />
        <Route path="/overlay" element={<OverlayPage />} />
        <Route path="*" element={<Navigate to="/" replace />} />
      </Routes>
    </BrowserRouter>
  )
}