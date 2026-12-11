import { useState, useEffect } from 'react'
import { Markdown } from './Markdown'
import { invoke } from '@tauri-apps/api/core'

interface HistoryEntry {
  id: string
  mode: 'mcq' | 'dsa' | 'behavioral'
  question: string
  answer: string
  timestamp: number
}

export function HistoryView() {
  const [history, setHistory] = useState<HistoryEntry[]>([])
  const [selectedEntry, setSelectedEntry] = useState<HistoryEntry | null>(null)

  useEffect(() => {
    loadHistory()
  }, [])

  const loadHistory = async () => {
    try {
      // In a real implementation, this would come from a history store
      // For now, we'll use the Zustand store from the frontend
      // This is a placeholder - the actual history would come from the backend
    } catch (e) {
      console.error('Failed to load history:', e)
    }
  }

  const handleCopy = async (text: string) => {
    await invoke('copy_to_clipboard', { text })
  }

  const formatDate = (timestamp: number) => {
    return new Date(timestamp).toLocaleString()
  }

  const getModeColor = (mode: string) => {
    switch (mode) {
      case 'mcq': return 'bg-blue-100 text-blue-700'
      case 'dsa': return 'bg-green-100 text-green-700'
      case 'behavioral': return 'bg-purple-100 text-purple-700'
      default: return 'bg-gray-100 text-gray-700'
    }
  }

  return (
    <div className="flex flex-col h-full p-4">
      <div className="flex items-center justify-between mb-4">
        <h2 className="text-xl font-semibold">History</h2>
        <button
          onClick={() => invoke('clear_history').catch(console.error)}
          className="text-sm text-red-600 hover:underline"
        >
          Clear History
        </button>
      </div>

      {history.length === 0 ? (
        <div className="flex flex-col items-center justify-center h-64 text-muted-foreground">
          <svg className="w-12 h-12 mb-4 opacity-50" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
          </svg>
          <p className="text-lg">No history yet</p>
          <p className="text-sm">Capture some questions to see them here</p>
        </div>
      ) : (
        <div className="space-y-3 overflow-y-auto flex-1">
          {history.map((entry) => (
            <div
              key={entry.id}
              className="border rounded-lg overflow-hidden hover:bg-muted/50 transition"
            >
              <div className="p-3 border-b bg-muted/30 flex items-center justify-between">
                <div className="flex items-center gap-2">
                  <span className={`px-2 py-0.5 text-xs rounded ${getModeColor(entry.mode)}`}>
                    {entry.mode.toUpperCase()}
                  </span>
                  <span className="text-xs text-muted-foreground">{formatDate(entry.timestamp)}</span>
                </div>
                <button
                  onClick={() => setSelectedEntry(entry)}
                  className="text-sm text-primary hover:underline"
                >
                  View
                </button>
              </div>
              <div className="p-3">
                <p className="text-sm font-medium truncate">{entry.question.slice(0, 100)}...</p>
              </div>
            </div>
          ))}
        </div>
      )}

      {/* Detail Modal */}
      {selectedEntry && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50">
          <div className="bg-background rounded-xl border shadow-2xl w-full max-w-2xl max-h-[80vh] overflow-hidden flex flex-col">
            <div className="p-4 border-b flex items-center justify-between">
              <div className="flex items-center gap-2">
                <span className={`px-2 py-0.5 text-xs rounded ${getModeColor(selectedEntry.mode)}`}>
                  {selectedEntry.mode.toUpperCase()}
                </span>
                <span className="text-sm text-muted-foreground">{formatDate(selectedEntry.timestamp)}</span>
              </div>
              <div className="flex items-center gap-2">
                <button
                  onClick={() => handleCopy(selectedEntry.answer)}
                  className="px-3 py-1 text-sm bg-primary text-primary-foreground rounded hover:opacity-90"
                >
                  Copy Answer
                </button>
                <button
                  onClick={() => setSelectedEntry(null)}
                  className="p-2 hover:bg-accent rounded-lg transition"
                >
                  <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
                  </svg>
                </button>
              </div>
            </div>
            <div className="p-4 overflow-y-auto flex-1">
              <div className="mb-3">
                <span className="text-xs font-medium text-muted-foreground">Question:</span>
                <p className="text-sm mt-1">{selectedEntry.question}</p>
              </div>
              <div>
                <span className="text-xs font-medium text-muted-foreground">Answer:</span>
                <Markdown content={selectedEntry.answer} className="text-sm prose prose-sm max-w-none mt-1" />
              </div>
            </div>
          </div>
        </div>
      )}
    </div>
  )
}

function getModeColor(mode: string) {
  switch (mode) {
    case 'mcq': return 'bg-blue-100 text-blue-700'
    case 'dsa': return 'bg-green-100 text-green-700'
    case 'behavioral': return 'bg-purple-100 text-purple-700'
    default: return 'bg-gray-100 text-gray-700'
  }
}

function formatDate(timestamp: number) {
  return new Date(timestamp).toLocaleString()
}

export { HistoryView }