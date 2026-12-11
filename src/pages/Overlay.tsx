import { OverlayWindow } from '../components/OverlayWindow'
import { useOverlayStore } from '../store'

export default function OverlayPage() {
  const { isVisible, setVisible } = useOverlayStore()

  // The overlay window is managed by Tauri, this component just renders the UI
  return <OverlayWindow onClose={() => setVisible(false)} />
}