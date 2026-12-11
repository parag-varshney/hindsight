import { useState } from 'react'
import { Markdown } from './Markdown'
import { invoke } from '@tauri-apps/api/core'

interface CaptureViewProps {
  onCapture: (mode: 'mcq' | 'dsa' | 'behavioral') => Promise<void>
  apiKey: string
}

export function CaptureView({ onCapture, apiKey }: CaptureViewProps) {
  const [currentAnswer, setCurrentAnswer] = useState<string | null>(null)
  const [isLoading, setIsLoading] = useState(false)
  const [error, setError] = useState<string | null>(null)

  const handleCapture = async (mode: 'mcq' | 'dsa' | 'behavioral') => {
    if (!apiKey) {
      setError('Please configure your OpenAI API key in Settings first')
      return
    }
    setIsLoading(true)
    setError(null)
    try {
      await onCapture(mode)
    } catch (e) {
      setError(String(e))
    } finally {
      setIsLoading(false)
    }
  }

  // Listen for answers from backend
  // Note: In a real implementation, this would use the event system
  // For now, we'll rely on the parent component to pass the answer

  return (
    <div className="flex flex-col h-full p-4">
      {/* Quick Capture Buttons */}
      <div className="grid grid-cols-3 gap-3 mb-4">
        <CaptureButton
          mode="mcq"
          label="MCQ"
          shortcut="Ctrl+M"
          description="Multiple choice"
          onClick={() => handleCapture('mcq')}
          disabled={isLoading}
        />
        <CaptureButton
          mode="dsa"
          label="DSA"
          shortcut="Ctrl+D"
          description="Algorithmic"
          onClick={() => handleCapture('dsa')}
          disabled={isLoading}
        />
        <CaptureButton
          mode="behavioral"
          label="Behavioral"
          shortcut="Ctrl+B"
          description="STAR format"
          onClick={() => handleCapture('behavioral')}
          disabled={isLoading}
        />
      </div>

      {/* Error Display */}
      {error && (
        <div className="mb-4 p-3 bg-red-50 border border-red-200 rounded-lg text-red-700 text-sm">
          {error}
        </div>
      )}

      {/* Loading State */}
      {isLoading && (
        <div className="flex items-center justify-center py-8 text-muted-foreground">
          <svg className="animate-spin h-6 w-6" viewBox="0 0 24 24">
            <circle className="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="4" fill="none" />
            <path className="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z" />
          </svg>
          <span className="ml-3">Analyzing...</span>
        </div>
      )}

      {/* Answer Display */}
      {/* Note: In a full implementation, this would be populated by the event system */}
      <div className="border rounded-lg p-3 bg-muted/30 min-h-[200px]">
        <div className="flex items-center justify-between mb-2">
          <span className="text-xs font-medium text-muted-foreground">Latest Answer</span>
          <button
            onClick={() => invoke('copy_to_clipboard', { text: currentAnswer || '' })}
            className="text-xs text-primary hover:underline"
            disabled={!currentAnswer}
          >
            Copy
          </button>
        </div>
        <Markdown content={currentAnswer || 'Press a capture button or use global hotkeys (Ctrl+M, Ctrl+D, Ctrl+B) to analyze screen content.'} className="text-sm prose prose-sm max-w-none" />
      </div>
    </div>
  )
}

function CaptureButton({
  mode,
  label,
  shortcut,
  description,
  onClick,
  disabled
}: {
  mode: string
  label: string
  shortcut: string
  description: string
  onClick: () => void
  disabled: boolean
}) {
  return (
    <button
      onClick={onClick}
      disabled={disabled}
      className={`p-3 border rounded-lg hover:bg-accent transition flex flex-col items-center gap-1 ${disabled ? 'opacity-50 cursor-not-allowed' : ''}`}
    >
      <div className="flex items-baseline gap-1">
        <span className="font-medium">{label}</span>
        <kbd className="px-1.5 py-0.5 bg-muted rounded text-xs font-mono">
          {shortcut}
        </kbd>
      </div>
      <p className="text-xs text-muted-foreground">{description}</p>
    </button>
  )
}

export { CaptureView }