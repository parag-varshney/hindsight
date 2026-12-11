import { useState } from 'react'
import { invoke } from '@tauri-apps/api/core'

interface SettingsViewProps {
  apiKey: string
  model: string
  onApiKeyChange: (key: string) => void
  onModelChange: (model: string) => void
  onClose: () => void
}

export function SettingsView({
  apiKey,
  model,
  onApiKeyChange,
  onModelChange,
  onClose
}: SettingsViewProps) {
  const [testResult, setTestResult] = useState<{ success: boolean; message: string } | null>(null)
  const [isTesting, setIsTesting] = useState(false)
  const [prompts, setPrompts] = useState<Record<string, string>>({})
  const [editingPrompt, setEditingPrompt] = useState<'mcq' | 'dsa' | 'behavioral' | null>(null)
  const [customPrompt, setCustomPrompt] = useState('')

  const models = [
    { id: 'gpt-4o', name: 'GPT-4o (Recommended)' },
    { id: 'gpt-4o-mini', name: 'GPT-4o Mini (Faster, Cheaper)' },
    { id: 'gpt-4-turbo', name: 'GPT-4 Turbo' },
    { id: 'gpt-3.5-turbo', name: 'GPT-3.5 Turbo' },
  ]

  const defaultPrompts = {
    mcq: `Analyze this multiple choice question. Identify:
1. The question being asked
2. All answer options (A, B, C, D, etc.)
3. The correct answer with clear explanation
4. Why the other options are incorrect

Format your response clearly with the correct answer highlighted.`,
    dsa: `This is a coding/algorithmic problem. Provide:
1. Problem understanding & approach
2. Optimal algorithm with time/space complexity
3. Clean, well-commented code in the detected language
4. Edge cases handled
5. Alternative approaches if relevant

Focus on interview-ready solutions.`,
    behavioral: `This is a behavioral interview question. Provide a structured answer using the STAR format:
- Situation: Context
- Task: Your responsibility
- Action: What you did (specific steps)
- Result: Outcome with metrics if possible

Include key talking points and variations for different experience levels.`,
  }

  const handleTestConnection = async () => {
    if (!apiKey.trim()) return
    setIsTesting(true)
    try {
      const result = await invoke('test_openai_connection', { apiKey })
      setTestResult(result as any)
    } catch (e) {
      setTestResult({ success: false, message: String(e) })
    } finally {
      setIsTesting(false)
    }
  }

  const handleSave = async () => {
    await invoke('save_config', { apiKey, model })
    onClose()
  }

  const handlePromptEdit = (type: 'mcq' | 'dsa' | 'behavioral') => {
    setEditingPrompt(type)
    setCustomPrompt(prompts[type] || defaultPrompts[type])
  }

  const handlePromptSave = async (type: 'mcq' | 'dsa' | 'behavioral') => {
    const newPrompts = { ...prompts, [type]: customPrompt }
    setPrompts(newPrompts)
    await invoke('save_prompts', { prompts: newPrompts })
    setEditingPrompt(null)
  }

  return (
    <div className="flex flex-col h-full p-4 overflow-y-auto">
      {/* Header */}
      <div className="flex items-center justify-between mb-6 pb-4 border-b">
        <h2 className="text-xl font-semibold">Settings</h2>
        <button onClick={onClose} className="p-2 hover:bg-accent rounded-lg transition">
          <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
          </svg>
        </button>
      </div>

      {/* API Key Section */}
      <section className="mb-6">
        <h3 className="font-medium mb-3">OpenAI API Configuration</h3>
        <div className="flex gap-2 mb-2">
          <input
            type="password"
            value={apiKey}
            onChange={(e) => onApiKeyChange(e.target.value)}
            placeholder="sk-... or sk-proj-..."
            className="flex-1 px-3 py-2 border rounded-lg bg-background"
          />
          <button
            onClick={handleTestConnection}
            disabled={isTesting || !apiKey.trim()}
            className="px-4 py-2 bg-primary text-primary-foreground rounded-lg hover:opacity-90 disabled:opacity-50"
          >
            {isTesting ? 'Testing...' : 'Test Connection'}
          </button>
        </div>
        {testResult && (
          <p className={`text-sm ${testResult.success ? 'text-green-600' : 'text-red-600'}`}>
            {testResult.message}
          </p>
        )}
        <p className="text-xs text-muted-foreground mt-1">
          Get your API key from <a href="https://platform.openai.com/api-keys" target="_blank" rel="noopener" className="underline">OpenAI Platform</a>
        </p>
      </section>

      {/* Model Selection */}
      <section className="mb-6">
        <h3 className="font-medium mb-3">Model</h3>
        <select
          value={model}
          onChange={(e) => onModelChange(e.target.value)}
          className="w-full px-3 py-2 border rounded-lg bg-background"
        >
          {models.map((m) => (
            <option key={m.id} value={m.id}>{m.name}</option>
          ))}
        </select>
      </section>

      {/* Prompt Templates */}
      <section className="mb-6">
        <h3 className="font-medium mb-3">Prompt Templates</h3>
        <p className="text-xs text-muted-foreground mb-3">
          Customize prompts for each mode. Changes are saved automatically.
        </p>
        <div className="space-y-3">
          {(['mcq', 'dsa', 'behavioral'] as const).map((type) => (
            <div key={type} className="border rounded-lg overflow-hidden">
              <div className="p-3 bg-muted/50 flex items-center justify-between">
                <span className="font-medium capitalize">{type === 'dsa' ? 'DSA/Algo' : type}</span>
                {editingPrompt === type ? (
                  <div className="flex gap-2">
                    <button
                      onClick={() => handlePromptSave(type)}
                      className="px-3 py-1 text-sm bg-primary text-primary-foreground rounded"
                    >
                      Save
                    </button>
                    <button
                      onClick={() => setEditingPrompt(null)}
                      className="px-3 py-1 text-sm border rounded"
                    >
                      Cancel
                    </button>
                  </div>
                ) : (
                  <button
                    onClick={() => handlePromptEdit(type)}
                    className="text-sm text-primary hover:underline"
                  >
                    Edit
                  </button>
                )}
              </div>
              {editingPrompt === type ? (
                <textarea
                  value={customPrompt}
                  onChange={(e) => setCustomPrompt(e.target.value)}
                  rows={6}
                  className="w-full p-3 border-none bg-transparent focus:outline-none font-mono text-sm resize-none"
                />
              ) : (
                <pre className="p-3 text-sm text-muted-foreground font-mono whitespace-pre-wrap">
                  {prompts[type] || defaultPrompts[type]}
                </pre>
              )}
            </div>
          ))}
        </div>
      </section>

      {/* Hotkeys Info */}
      <section className="mb-6 pt-4 border-t">
        <h3 className="font-medium mb-3">Global Hotkeys</h3>
        <div className="grid grid-cols-3 gap-2 text-sm">
          <div className="p-2 bg-muted/50 rounded">
            <kbd className="px-2 py-1 bg-background rounded font-mono">Ctrl+M</kbd>
            <span className="ml-2 text-muted-foreground">MCQ Mode</span>
          </div>
          <div className="p-2 bg-muted/50 rounded">
            <kbd className="px-2 py-1 bg-background rounded font-mono">Ctrl+D</kbd>
            <span className="ml-2 text-muted-foreground">DSA Mode</span>
          </div>
          <div className="p-2 bg-muted/50 rounded">
            <kbd className="px-2 py-1 bg-background rounded font-mono">Ctrl+B</kbd>
            <span className="ml-2 text-muted-foreground">Behavioral</span>
          </div>
        </div>
        <p className="text-xs text-muted-foreground mt-2">
          Hotkeys work globally when the application is running.
        </p>
      </section>

      {/* Save Button */}
      <button
        onClick={handleSave}
        className="w-full py-3 bg-primary text-primary-foreground rounded-lg font-medium hover:opacity-90 transition"
      >
        Save & Close
      </button>
    </div>
  )
}

const models = [
  { id: 'gpt-4o', name: 'GPT-4o (Recommended)' },
  { id: 'gpt-4o-mini', name: 'GPT-4o Mini (Faster, Cheaper)' },
  { id: 'gpt-4-turbo', name: 'GPT-4 Turbo' },
  { id: 'gpt-3.5-turbo', name: 'GPT-3.5 Turbo' },
]

const defaultPrompts = {
  mcq: `Analyze this multiple choice question. Identify:
1. The question being asked
2. All answer options (A, B, C, D, etc.)
3. The correct answer with clear explanation
4. Why the other options are incorrect

Format your response clearly with the correct answer highlighted.`,
  dsa: `This is a coding/algorithmic problem. Provide:
1. Problem understanding & approach
2. Optimal algorithm with time/space complexity
3. Clean, well-commented code in the detected language
4. Edge cases handled
5. Alternative approaches if relevant

Focus on interview-ready solutions.`,
  behavioral: `This is a behavioral interview question. Provide a structured answer using the STAR format:
- Situation: Context
- Task: Your responsibility
- Action: What you did (specific steps)
- Result: Outcome with metrics if possible

Include key talking points and variations for different experience levels.`,
}

export { SettingsView }