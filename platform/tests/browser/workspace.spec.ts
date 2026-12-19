import { test, expect, type Page } from '@playwright/test';
import { readFileSync } from 'node:fs';
import axe from 'axe-core';
import type { WorkspaceProps } from '../../resources/js/types/workspace';

const entry = (
    JSON.parse(readFileSync('public/build/manifest.json', 'utf8')) as Record<string, { file: string; css: string[] }>
)['resources/js/app.tsx'];
const fixture: WorkspaceProps = {
    can_manage_documents: true,
    name: 'Nusantara Group',
    account: 'Ayu Pratama',
    selector: 'https://example.test/auth/tenants',
    companies: [
        {
            locale: null,
            lock_version: 0,
            id: 'a',
            code: 'NSI',
            name: 'PT Nusantara Industri',
            currency: 'IDR',
            timezone: 'Asia/Jakarta',
        },
        {
            locale: null,
            lock_version: 0,
            id: 'b',
            code: 'MT',
            name: 'Mitra Teknik',
            currency: 'IDR',
            timezone: 'Asia/Makassar',
        },
    ],
    current: 'a',
    view: 'overview',
    navigation: ['overview', 'organization', 'access', 'settings'],
    locale: 'id',
    business_date: '2026-08-01',
    settings: {
        tenant_locale: 'id',
        zones: ['Asia/Jakarta', 'Asia/Makassar', 'Asia/Tokyo'],
        currencies: ['IDR', 'JPY'],
        example: '1234.57',
        policy: { code: 'IDR', minor_units: 2, rounding_mode: 'half_up', lock_version: 0 },
    },
    units: [
        { name: 'Operasional', kind: 'business_unit', code: 'OPS', depth: 0, lock_version: 1 },
        { name: 'Jakarta', kind: 'site', code: 'JKT', depth: 1, lock_version: 0 },
        { name: 'Gudang Utama', kind: 'warehouse', code: 'WH-01', depth: 2, lock_version: 0 },
        { name: 'Sumber Daya Manusia', kind: 'department', code: 'HR', depth: 1, lock_version: 2 },
        { name: 'Surabaya', kind: 'site', code: 'SBY', depth: 1, lock_version: 0 },
    ],
    q: '',
    sort: 'tree',
    page: 1,
    pages: 1,
    total: 5,
    delegation: [{ site: null, roles: ['reader', 'delegator', 'manager'] }],
    assignments: [{ user: '23', site: 'JKT', role: 'manager' }],
};

// Exercise compiled assets and the Inertia protocol with synthetic data. Rust tests cover real sessions and DB writes.
async function serve(page: Page, initial: string | null = 'a') {
    let current = initial;
    await page.route('**/*', async (route) => {
        const request = route.request();
        const url = new URL(request.url());
        if (url.origin !== 'https://example.test') return route.abort();
        if (/^\/build\/assets\/[\w.-]+$/.test(url.pathname)) return route.fulfill({ path: 'public' + url.pathname });
        if (url.pathname === '/workspace/company' && request.method() === 'POST') {
            const body = request.postDataJSON() as { company: string };
            current = body.company;
        }
        const login = url.pathname === '/auth/login';
        const notifications = url.pathname === '/workspace/notifications';
        const data = {
            component: login ? 'auth/Login' : notifications ? 'auth/Notifications' : 'auth/Workspace',
            props: {
                errors: {},
                ...fixture,
                ...(notifications && {
                    company: current,
                    messages: [
                        {
                            id: 'one',
                            resource_id: '019abcde-0000-7000-8000-000000000001',
                            locale: 'id',
                            read: false,
                            created_at: '2026-12-18T00:00:00Z',
                            message: 'Dokumen berhasil diunggah.',
                        },
                    ],
                    preferences: { enabled: true, locale: null, lock_version: 0 },
                }),
                current,
                navigation: current ? fixture.navigation : ['overview'],
                view: url.searchParams.get('view') ?? 'overview',
            },
            url: url.pathname + url.search,
            version: 'test',
            flash: {},
            encryptHistory: true,
            clearHistory: false,
        };
        if (request.headers()['x-inertia']) return route.fulfill({ json: data, headers: { 'x-inertia': 'true' } });
        return route.fulfill({
            contentType: 'text/html',
            body: `<!DOCTYPE html><html lang="id"><head><meta name="viewport" content="width=device-width, initial-scale=1"><title>Universal ERP</title><link rel="stylesheet" href="/build/${entry.css[0]}"></head><body><script type="application/json" data-page="app">${JSON.stringify(data).replaceAll('<', '\\u003c')}</script><div id="app"></div><script type="module" src="/build/${entry.file}"></script></body></html>`,
        });
    });
}

async function scan(page: Page) {
    await expect(page.locator('h1')).toBeVisible();
    expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
    await page.addScriptTag({ content: axe.source });
    const failures = await page.evaluate(async () => {
        const result = await (window as unknown as Window & { axe: typeof axe }).axe.run();
        return result.violations
            .filter((v) => ['critical', 'serious'].includes(v.impact ?? ''))
            .map((v) => [v.id, v.nodes.map((n) => n.target)]);
    });
    expect(failures).toEqual([]);
}

for (const locale of ['id', 'en']) {
    test('keyboard and accessibility ' + locale, async ({ page }, info) => {
        const id = locale === 'id';
        await serve(page);
        await page.goto('https://example.test/auth/login');
        if (!id) await page.getByRole('button', { name: 'English' }).press('Enter');
        await expect(page.locator('h1')).toHaveText(id ? 'Masuk' : 'Sign in');
        await scan(page);
        await page.goto('https://example.test/workspace/home');
        await expect(page.locator('h1')).toHaveText(id ? 'Ringkasan' : 'Overview');
        await scan(page);
        await page.screenshot({ path: info.outputPath('overview.png'), fullPage: true });
        const change = page.getByRole('button', { name: id ? 'Ganti perusahaan' : 'Switch company' });
        await change.focus();
        await page.keyboard.press('Enter');
        await expect(page.getByRole('dialog')).toBeVisible();
        await scan(page);
        await page.keyboard.press('Escape');
        await expect(change).toBeFocused();
        await change.press('Enter');
        await page.getByRole('button', { name: /Mitra Teknik/ }).press('Enter');
        await expect(page.getByRole('heading', { name: 'Mitra Teknik' })).toBeVisible();
        await page.getByRole('link', { name: id ? 'Organisasi' : 'Organization', exact: true }).press('Enter');
        await expect(page.getByRole('searchbox')).toBeVisible();
        await scan(page);
        await page.getByRole('button', { name: /Gudang Utama/ }).press('Enter');
        await expect(page.getByRole('dialog')).toBeVisible();
        await page.keyboard.press('Escape');
        await page.getByRole('link', { name: id ? 'Kelola akses' : 'Manage access' }).press('Enter');
        await expect(page.locator('input[name=email]')).toBeVisible();
        await scan(page);
        await page.setViewportSize({ width: 360, height: 780 });
        await scan(page);
        await page.setViewportSize({ width: 1280, height: 900 });
        await page.getByRole('link', { name: id ? 'Pengaturan' : 'Settings' }).press('Enter');
        await expect(page.getByLabel(id ? 'Bahasa perusahaan' : 'Company language')).toHaveValue('inherit');
        await expect(page.getByText(/→/)).toContainText(id ? '1.234,57' : '1,234.57');
        await scan(page);
        await page.screenshot({ path: info.outputPath('settings.png'), fullPage: true });
        await page.setViewportSize({ width: 360, height: 780 });
        await scan(page);
        await page.getByRole('button', { name: id ? 'Menu utama' : 'Main menu' }).press('Enter');
        await page
            .getByRole('dialog')
            .getByRole('link', { name: id ? 'Ringkasan' : 'Overview' })
            .press('Enter');
        await expect(page.locator('h1')).toHaveText(id ? 'Ringkasan' : 'Overview');
        await scan(page);
        await page.screenshot({ path: info.outputPath('mobile.png'), fullPage: true });
    });
}

test('first visit, account menu and revocation confirmation', async ({ page }) => {
    await serve(page, null);
    await page.goto('https://example.test/workspace/home');
    await expect(page.getByRole('link', { name: 'Kelola akses' })).toHaveCount(0);
    await page.getByRole('searchbox').fill('NSI');
    await expect(page.getByRole('button', { name: /Mitra Teknik/ })).toHaveCount(0);
    await scan(page);
    await page.getByRole('button', { name: /PT Nusantara Industri/ }).press('Enter');
    await page.getByRole('button', { name: 'Ayu Pratama' }).press('Enter');
    await expect(page.getByRole('dialog').getByRole('link')).toHaveAttribute('href', fixture.selector);
    await page.keyboard.press('Escape');
    await page.getByRole('link', { name: 'Kelola akses' }).press('Enter');
    await page.getByLabel('Email anggota').fill('member@example.test');
    await page.getByLabel('Tindakan').selectOption('revoke');
    await page.getByRole('button', { name: 'Simpan perubahan' }).press('Enter');
    await expect(page.getByRole('dialog')).toContainText('member@example.test');
    await scan(page);
    await page.keyboard.press('Escape');
    await expect(page.getByRole('button', { name: 'Simpan perubahan' })).toBeFocused();
});

test('submits the selected company and saved version with the new defaults', async ({ page }) => {
    await serve(page);
    await page.goto('https://example.test/workspace/home?view=settings');
    await page.getByLabel('Bahasa perusahaan').selectOption('en');
    await page.getByLabel('Zona waktu').selectOption('Asia/Tokyo');
    await page.getByLabel('Mata uang', { exact: true }).selectOption('JPY');
    const submitted = page.waitForRequest(
        (request) => request.method() === 'POST' && request.url().endsWith('/workspace/settings'),
    );
    await page.getByRole('button', { name: 'Simpan perubahan' }).press('Enter');
    expect((await submitted).postDataJSON()).toMatchObject({
        company: 'a',
        lock_version: '0',
        locale: 'en',
        timezone: 'Asia/Tokyo',
        currency: 'JPY',
    });
});

test('document inbox on mobile', async ({ page }) => {
    await page.setViewportSize({ width: 360, height: 780 });
    await serve(page);
    await page.goto('https://example.test/workspace/home');
    await page.getByRole('link', { name: 'Notifikasi dokumen' }).press('Enter');
    await expect(page.getByText('Dokumen berhasil diunggah.')).toBeVisible();
    await page.getByLabel('Notifikasi baru').selectOption('off');
    await expect(page.getByRole('button', { name: 'Tandai dibaca' })).toBeEnabled();
    await scan(page);
});
