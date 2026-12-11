import { useEffect, useState } from 'react'
import { BrowserRouter, Routes, Route, Navigate } from 'react-router-dom'
import { SettingsView } from './components/SettingsView'
import { CaptureView } from './components/CaptureView'
import { HistoryView } from './components/HistoryView'
import { useStore } from './store'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'

function App() {
  const [currentView, setCurrentView] = useState<'capture' | 'settings' | 'history'>('capture')
  const [isWindowVisible, setIsWindowVisible] = useState(false)
  const { setApiKey, setModel, apiKey, model } = useStore()

  useEffect(() => {
    // Load stored config
    invoke('load_config').then((config: any) => {
      if (config.api_key) setApiKey(config.api_key)
      if (config.model) setModel(config.model)
    })

    // Listen for window toggle from tray
    const unlistenToggle = listen('toggle-window', () => {
      setIsWindowVisible(prev => !prev)
    })

    // Listen for capture hotkeys
    const unlistenMcq = listen('capture-mcq', () => invoke('capture_and_analyze', { mode: 'mcq' }))
    const unlistenDsa = listen('capture-dsa', () => invoke('capture_and_analyze', { mode: 'dsa' }))
    const unlistenBehavioral = listen('capture-behavioral', () => invoke('capture_and_analyze', { mode: 'behavioral' }))

    // Listen for window visibility changes
    const unlistenShow = listen('show-window', () => setIsWindowVisible(true))
    const unlistenHide = listen('hide-window', () => setIsWindowVisible(false))

    return () => {
      unlistenToggle.then(fn => fn())
      unlistenMcq.then(fn => fn())
      unlistenDsa.then(fn => fn())
      unlistenBehavioral.then(fn => fn())
      unlistenShow.then(fn => fn())
      unlistenHide.then(fn => fn())
    }
  }, [setApiKey, setModel])

  const handleCapture = async (mode: 'mcq' | 'dsa' | 'behavioral') => {
    if (!apiKey) {
      alert('Please configure your OpenAI API key in Settings first')
      setCurrentView('settings')
      return
    }
    await invoke('capture_and_analyze', { mode })
  }

  return (
    <BrowserRouter>
      <Routes>
        <Route path="/" element={
          <div className="min-h-screen bg-background flex flex-col">
            {/* Header */}
            <header className="border-b px-4 py-3 flex items-center justify-between bg-background">
              <h1 className="text-lg font-semibold">Hindsight</h1>
              <div className="flex items-center gap-4">
                <StatusIndicator 
                  label="API" 
                  status={apiKey ? 'connected' : 'disconnected'} 
                />
                <button
                  onClick={() => setCurrentView(v => v === 'settings' ? 'capture' : 'settings')}
                  className="p-2 hover:bg-accent rounded-lg transition"
                  title={currentView === 'settings' ? 'Back to Capture' : 'Settings'}
                >
                  <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z" />
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" />
                  </svg>
                </button>
                <button
                  onClick={() => invoke('hide_window')}
                  className="p-2 hover:bg-accent rounded-lg transition"
                  title="Hide Window"
                >
                  <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
                  </svg>
                </button>
              </div>
            </header>

            {/* Main Content */}
            <main className="flex-1 overflow-hidden">
              {currentView === 'capture' && <CaptureView onCapture={handleCapture} apiKey={apiKey} />}
              {currentView === 'settings' && (
                <SettingsView 
                  apiKey={apiKey} 
                  model={model} 
                  onApiKeyChange={setApiKey} 
                  onModelChange={setModel} 
                  onClose={() => setCurrentView('capture')}
                />
              )}
              {currentView === 'history' && <HistoryView />}
            </main>
          </div>
        } />
        <Route path="*" element={<Navigate to="/" replace />} />
      </Routes>
    </BrowserRouter>
  )
}

function StatusIndicator({ label, status }: { label: string; status: 'connected' | 'disconnected' }) {
  return (
    <div className="flex items-center gap-1.5 text-xs text-muted-foreground">
      <span className={`w-1.5 h-1.5 rounded-full ${status === 'connected' ? 'bg-green-500' : 'bg-red-500'}`} />
      <span>{label}: {status === 'connected' ? 'Ready' : 'Not Set'}</span>
    </div>
  )
}

export default App