// @vitest-environment jsdom
import { expect, test } from 'vitest';
import { mount, unmount } from 'svelte';
import { getByRole } from '@testing-library/dom';
import '@testing-library/jest-dom/vitest';
import App from './App.svelte';

test('each mount renders one visible Hubby heading without a desktop bridge', async () => {
  const target = document.createElement('div');
  document.body.append(target);
  try {
    for (let i = 0; i < 2; i++) {
      const app = mount(App, { target });
      try {
        const heading = getByRole(target, 'heading', { level: 1 });
        expect(heading).toHaveAccessibleName('Hubby');
        expect(heading).toBeVisible();
      } finally {
        await unmount(app);
      }
      expect(target).toBeEmptyDOMElement();
    }
  } finally {
    target.remove();
  }
});
