import '@testing-library/jest-dom/vitest';
import { cleanup } from '@testing-library/react';
import { afterEach } from 'vitest';
import { reloadDisplay } from '../state/display';

// Sans `globals`, Testing Library ne démonte pas tout seul entre deux tests.
afterEach(() => {
  cleanup();
  localStorage.clear();
  reloadDisplay();
  delete document.documentElement.dataset.theme;
});
