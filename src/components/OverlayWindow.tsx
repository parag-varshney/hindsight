import { useEffect, useRef, useState } from 'react'
import { useOverlayStore } from '../store'
import { Markdown } from './Markdown'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'

export function OverlayWindow({ onClose }: { onClose: () => void }) {
  const { currentAnswer, history, setAnswer, addToHistory, setVisible } = useOverlayStore()
  const [isExpanded, setIsExpanded] = useState(true)
  const [opacity, setOpacity] = useState(0.95)
  const [isDragging, setIsDragging] = useState(false)
  const [dragOffset, setDragOffset] = useState({ x: 0, y: 0 })
  const windowRef = useRef<HTMLDivElement>(null)

  useEffect(() => {
    // Listen for new answers from backend
    const unlistenAnswer = listen('overlay-answer', (event: any) => {
      const { mode, question, answer } = event.payload
      setAnswer(answer)
      addToHistory({
        id: crypto.randomUUID(),
        mode,
        question,
        answer,
        timestamp: Date.now(),
      })
      setVisible(true)
    })

    const unlistenClear = listen('overlay-clear', () => {
      setAnswer(null)
    })

    return () => {
      unlistenAnswer.then(fn => fn())
      unlistenClear.then(fn => fn())
    }
  }, [setAnswer, addToHistory, setVisible])

  const handleMouseDown = (e: React.MouseEvent) => {
    if (e.target === windowRef.current || (e.target as HTMLElement).closest('.drag-handle')) {
      setIsDragging(true)
      setDragOffset({
        x: e.clientX - (windowRef.current?.getBoundingClientRect().left || 0),
        y: e.clientY - (windowRef.current?.getBoundingClientRect().top || 0),
      })
    }
  }

  useEffect(() => {
    const handleMove = (e: MouseEvent) => {
      if (!isDragging || !windowRef.current) return
      invoke('move_overlay_window', {
        x: e.clientX - dragOffset.x,
        y: e.clientY - dragOffset.y,
      })
    }

    const handleUp = () => setIsDragging(false)

    window.addEventListener('mousemove', handleMove)
    window.addEventListener('mouseup', handleUp)
    return () => {
      window.removeEventListener('mousemove', handleMove)
      window.removeEventListener('mouseup', handleUp)
    }
  }, [isDragging, dragOffset])

  const handleCapture = async (mode: 'mcq' | 'dsa' | 'behavioral') => {
    await invoke('capture_and_analyze', { mode })
  }

  if (!isExpanded && !currentAnswer && history.length === 0) {
    return (
      <div
        ref={windowRef}
        className="fixed top-4 right-4 z-[999999] w-10 h-10 rounded-lg bg-primary/10 border border-primary/20 flex items-center justify-center cursor-move drag-handle"
        onMouseDown={handleMouseDown}
        title="Hindsight - Click to expand"
      >
        <svg className="w-5 h-5 text-primary" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9.663 17h4.673M12 3v1m6.364 1.636l-.707.707M21 12h-1M4 12H3m3.343-5.657l-.707-.707m2.828 9.9a5 5 0 117.072 0l-.548.547A3.374 3.374 0 0014 18.469V19a2 2 0 11-4 0v-.531c0-.895-.356-1.734-.988-2.386l-.548-.547z" />
        </svg>
      </div>
    )
  }

  return (
    <div
      ref={windowRef}
      className={`fixed top-4 right-4 z-[999999] w-96 max-h-[80vh] rounded-xl border bg-background/95 backdrop-blur-sm shadow-2xl transition-all duration-200 ${isExpanded ? '' : 'w-10 h-10'}`}
      style={{ opacity }}
      onMouseDown={handleMouseDown}
    >
      {/* Header / Collapsed state */}
      <div className="flex items-center justify-between p-3 border-b drag-handle cursor-move">
        <div className="flex items-center gap-2">
          <div className="w-2 h-2 rounded-full bg-green-500 animate-pulse" />
          <span className="font-medium text-sm">Hindsight</span>
          {currentAnswer && (
            <span className="px-2 py-0.5 text-xs bg-primary/10 text-primary rounded-full">
              New Answer
            </span>
          )}
        </div>
        <div className="flex items-center gap-1">
          <button
            onClick={(e) => { e.stopPropagation(); setOpacity(Math.max(0.3, opacity - 0.1)) }}
            className="p-1 hover:bg-accent rounded text-muted-foreground"
            title="Decrease opacity"
          >
            <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" />
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M2.458 12C3.732 7.943 7.523 5 12 5c4.478 0 8.268 2.943 9.542 7-1.274 4.057-5.064 7-9.542 7-4.477 0-8.268-2.943-9.542-7z" />
            </svg>
          </button>
          <button
            onClick={(e) => { e.stopPropagation(); setOpacity(Math.min(1, opacity + 0.1)) }}
            className="p-1 hover:bg-accent rounded text-muted-foreground"
            title="Increase opacity"
          >
            <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" />
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 5a7 7 0 010 14" />
            </svg>
          </button>
          <button
            onClick={(e) => { e.stopPropagation(); setIsExpanded(!isExpanded) }}
            className="p-1 hover:bg-accent rounded text-muted-foreground"
            title={isExpanded ? 'Collapse' : 'Expand'}
          >
            {isExpanded ? (
              <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M5 15l7-7 7 7" />
              </svg>
            ) : (
              <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 9l-7 7-7-7" />
              </svg>
            )}
          </button>
          <button
            onClick={(e) => { e.stopPropagation(); onClose(); setVisible(false) }}
            className="p-1 hover:bg-accent rounded text-muted-foreground"
            title="Close"
          >
            <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
            </svg>
          </button>
        </div>
      </div>

      {/* Expanded Content */}
      {isExpanded && (
        <div className="p-3 space-y-3 max-h-[70vh] overflow-y-auto scrollbar-hide">
          {/* Quick Capture Buttons */}
          <div className="grid grid-cols-3 gap-2">
            <button
              onClick={() => handleCapture('mcq')}
              className="py-2 px-3 text-sm border rounded-lg hover:bg-accent transition flex flex-col items-center gap-1"
            >
              <kbd className="px-1.5 py-0.5 bg-muted rounded text-xs font-mono">Ctrl+M</kbd>
              <span className="text-xs">MCQ</span>
            </button>
            <button
              onClick={() => handleCapture('dsa')}
              className="py-2 px-3 text-sm border rounded-lg hover:bg-accent transition flex flex-col items-center gap-1"
            >
              <kbd className="px-1.5 py-0.5 bg-muted rounded text-xs font-mono">Ctrl+D</kbd>
              <span className="text-xs">DSA</span>
            </button>
            <button
              onClick={() => handleCapture('behavioral')}
              className="py-2 px-3 text-sm border rounded-lg hover:bg-accent transition flex flex-col items-center gap-1"
            >
              <kbd className="px-1.5 py-0.5 bg-muted rounded text-xs font-mono">Ctrl+B</kbd>
              <span className="text-xs">Behavioral</span>
            </button>
          </div>

          {/* Current Answer */}
          {currentAnswer && (
            <div className="border rounded-lg p-3 bg-muted/30 animate-fade-in">
              <div className="flex items-center justify-between mb-2">
                <span className="text-xs font-medium text-muted-foreground">Latest Answer</span>
                <button
                  onClick={() => invoke('copy_to_clipboard', { text: currentAnswer })}
                  className="text-xs text-primary hover:underline"
                >
                  Copy
                </button>
              </div>
              <Markdown content={currentAnswer} className="text-sm prose prose-sm max-w-none" />
            </div>
          )}

          {/* History */}
          {history.length > 0 && (
            <div className="border-t pt-3">
              <h4 className="text-xs font-medium text-muted-foreground mb-2">Recent History</h4>
              <div className="space-y-2 max-h-60 overflow-y-auto">
                {history.slice(0, 10).map((entry) => (
                  <button
                    key={entry.id}
                    onClick={() => {
                      setAnswer(entry.answer)
                      invoke('copy_to_clipboard', { text: entry.answer })
                    }}
                    className="w-full text-left p-2 border rounded-lg hover:bg-accent transition flex items-start gap-2"
                  >
                    <span className="px-1.5 py-0.5 text-xs bg-primary/10 text-primary rounded">
                      {entry.mode.toUpperCase()}
                    </span>
                    <div className="flex-1 min-w-0">
                      <p className="text-xs font-medium truncate">{entry.question.slice(0, 60)}...</p>
                      <p className="text-xs text-muted-foreground truncate">{entry.answer.slice(0, 80)}...</p>
                    </div>
                  </button>
                ))}
              </div>
            </div>
          )}
        </div>
      )}
    </div>
  )
}