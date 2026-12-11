import { create } from 'zustand'
import { persist } from 'zustand/middleware'

interface ConfigState {
  apiKey: string
  model: string
  setApiKey: (key: string) => void
  setModel: (model: string) => void
  clearConfig: () => void
}

export const useStore = create<ConfigState>()(
  persist(
    (set) => ({
      apiKey: '',
      model: 'gpt-4o',
      setApiKey: (key) => set({ apiKey: key }),
      setModel: (model) => set({ model }),
      clearConfig: () => set({ apiKey: '', model: 'gpt-4o' }),
    }),
    {
      name: 'hindsight-config',
      partialize: (state) => ({ model: state.model }), // Don't persist API key in localStorage
    }
  )
)

interface HistoryEntry {
  id: string
  mode: 'mcq' | 'dsa' | 'behavioral'
  question: string
  answer: string
  timestamp: number
}

interface OverlayState {
  isVisible: boolean
  currentAnswer: string | null
  history: HistoryEntry[]
  setVisible: (visible: boolean) => void
  setAnswer: (answer: string | null) => void
  addToHistory: (entry: HistoryEntry) => void
  clearHistory: () => void
}

export const useOverlayStore = create<OverlayState>()(
  persist(
    (set) => ({
      isVisible: false,
      currentAnswer: null,
      history: [],
      setVisible: (visible) => set({ isVisible: visible }),
      setAnswer: (answer) => set({ currentAnswer: answer }),
      addToHistory: (entry) =>
        set((state) => ({
          history: [entry, ...state.history.slice(0, 49)],
        })),
      clearHistory: () => set({ history: [] }),
    }),
    {
      name: 'hindsight-overlay',
      partialize: (state) => ({ history: state.history }),
    }
  )
)