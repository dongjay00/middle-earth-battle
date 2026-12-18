import { createRoot } from 'react-dom/client';
import '@meb/core/engine/cards';
import '@meb/core/engine/cards2';
import '@meb/core/engine/cards3';
import '@meb/core/story/chapters';
import './styles.css';
import App from './ui/App';
import { MapArt } from './ui/MapArt';
import { AppExport } from './ui/AppExport';

// `#mapexport` renders only the antique map at 1600×900 so it can be captured to public/art/map_world.jpg
const exportMap = location.hash === '#mapexport';
// `#appexport` renders text-free card/board chrome for the mobile app's art export (scripts/export-app-art.mjs)
const exportApp = location.hash === '#appexport';
createRoot(document.getElementById('root')!).render(
  exportApp ? <AppExport /> : exportMap ? <div style={{ width: 1600, height: 900, position: 'absolute', left: 0, top: 0 }}><MapArt /></div> : <App />,
);

// The PWA was removed. Devices that installed it still run its service worker, which now unregisters
// itself (public/sw.js). Also drop any registration left in this browser on the next visit.
if ('serviceWorker' in navigator) {
  navigator.serviceWorker.getRegistrations().then((rs) => rs.forEach((r) => r.unregister())).catch(() => {});
}
if ('caches' in window) {
  caches.keys().then((ks) => ks.filter((k) => k.startsWith('meb-')).forEach((k) => caches.delete(k))).catch(() => {});
}
