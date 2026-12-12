import { act, fireEvent, render, screen, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { App } from '../App';
import { click, FakeHost, NO_TOTALS, status } from '../test/fakeHost';

async function renderClicks() {
  const fake = new FakeHost();
  fake.status = status('active');
  render(<App api={fake} />);
  await screen.findByRole('heading', { level: 1, name: 'Tableau de bord' });
  const nav = screen.getByRole('navigation', { name: 'Navigation principale' });
  fireEvent.click(within(nav).getByRole('button', { name: 'Clics' }));
  return fake;
}

describe('Clics', () => {
  it('liste les derniers appuis et filtre les bloqués', async () => {
    const fake = await renderClicks();
    act(() => {
      fake.emit({
        kind: 'snapshot',
        data: {
          tMs: 2000,
          cps: { detected: 3, passed: 2, blocked: 1 },
          clicks: [
            click(1000, 'passed', { transmitted: 15, gapMs: 67 }),
            click(1022, 'sameTick', { transmitted: 15, gapMs: 22, causeMs: 22 }),
            click(1090, 'passed', { transmitted: 16, gapMs: 68 }),
          ],
          totals: { ...NO_TOTALS, peakCps: 30 },
        },
      });
    });
    const journal = screen.getByRole('region', { name: 'Journal' });
    expect(await within(journal).findByText('16/18 sur 1 s')).toBeInTheDocument();
    expect(within(journal).getByText('même tick')).toBeInTheDocument();
    expect(within(journal).getByText('22 ms')).toBeInTheDocument();
    fireEvent.click(within(journal).getByRole('radio', { name: 'Bloqués' }));
    expect(within(journal).queryByText('16/18 sur 1 s')).not.toBeInTheDocument();
    expect(within(journal).getByText('même tick')).toBeInTheDocument();
    expect(screen.getByText('30 CPS')).toBeInTheDocument();
  });

  it("met l'affichage en pause sans toucher au moteur", async () => {
    const fake = await renderClicks();
    fireEvent.click(screen.getByRole('button', { name: 'Pause' }));
    expect(screen.getByText('En pause · le moteur filtre toujours')).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Reprendre' })).toHaveAttribute(
      'aria-pressed',
      'true',
    );
    fireEvent.click(screen.getByRole('radio', { name: '20 s' }));
    expect(screen.getByRole('region', { name: 'Timeline détaillée · 20 s' })).toBeInTheDocument();
    expect(fake.calls).toEqual([]);
  });

  it("résume l'histogramme pour les lecteurs d'écran", async () => {
    const fake = await renderClicks();
    act(() => {
      fake.emit({
        kind: 'snapshot',
        data: {
          tMs: 1500,
          cps: { detected: 3, passed: 2, blocked: 1 },
          clicks: [click(1100), click(1200), click(1300, 'limit')],
          totals: NO_TOTALS,
        },
      });
    });
    expect(
      await screen.findByRole('img', {
        name: 'Clics par seconde sur 30 s. Transmis au plus en une seconde : 2. Secondes avec des appuis bloqués : 1.',
      }),
    ).toBeInTheDocument();
  });
});
