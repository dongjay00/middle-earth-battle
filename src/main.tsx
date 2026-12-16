import { createRoot } from 'react-dom/client';
import './engine/cards';
import './engine/cards2';
import './engine/cards3';
import './story/chapters';
import './styles.css';
import App from './ui/App';
import { MapArt } from './ui/MapArt';

// `#mapexport` renders only the antique map at 1600×900 so it can be captured to public/art/map_world.jpg
const exportMap = location.hash === '#mapexport';
createRoot(document.getElementById('root')!).render(
  exportMap ? <div style={{ width: 1600, height: 900, position: 'absolute', left: 0, top: 0 }}><MapArt /></div> : <App />,
);

// PWA: offline cache + home-screen install (production builds only, so dev never serves stale files)
if (import.meta.env.PROD && 'serviceWorker' in navigator) {
  window.addEventListener('load', () => { navigator.serviceWorker.register('./sw.js').catch(() => {}); });
}
