import { StrictMode } from 'react';
// Polices embarquées, sous-ensembles latin et latin étendu seulement (accents, œ, æ).
import { createRoot } from 'react-dom/client';
import '@fontsource/inter/latin-400.css';
import '@fontsource/inter/latin-ext-400.css';
import '@fontsource/inter/latin-500.css';
import '@fontsource/inter/latin-ext-500.css';
import '@fontsource/inter/latin-600.css';
import '@fontsource/inter/latin-ext-600.css';
import '@fontsource/unbounded/latin-700.css';
import '@fontsource/unbounded/latin-ext-700.css';
import '@fontsource/unbounded/latin-800.css';
import '@fontsource/unbounded/latin-ext-800.css';
import '@fontsource/jetbrains-mono/latin-500.css';
import '@fontsource/jetbrains-mono/latin-ext-500.css';
import '@fontsource/jetbrains-mono/latin-700.css';
import '@fontsource/jetbrains-mono/latin-ext-700.css';
import './styles/index.css';
import { App } from './App';

const root = document.getElementById('root');
if (!root) {
  throw new Error('Élément #root absent de index.html');
}

createRoot(root).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
