import { Form, Head } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';
import type { WorkspaceProps } from '../../types/workspace';
import type { Translator, Locale } from '../../lib/i18n';
import { Icon } from '../ui/Icon';
import { Button, Dialog, IconButton, Link } from '../ui';

type Props = WorkspaceProps & { t: Translator };
export const address = (view: string) => '/workspace/home?view=' + view;

function Sidebar({ data }: { data: Props }) {
    const { name, selector, t, navigation, view } = data;
    return (
        <>
            <a
                href={selector}
                className="flex min-w-0 items-center gap-3 rounded-xl border border-current/20 px-3 py-3 hover:bg-blue-300/10"
            >
                <Icon name="business_unit" size={22} />
                <span className="min-w-0 flex-1">
                    <span className="block text-xs opacity-90">{t('switchWorkspace')}</span>
                    <span className="block text-sm wrap-anywhere font-semibold">{name}</span>
                </span>
                <Icon name="swap" size={17} />
            </a>
            <nav aria-label={t('menu')} className="mt-7 grid gap-1.5">
                {navigation.map((key) => (
                    <Link
                        key={key}
                        href={address(key)}
                        aria-current={view === key ? 'page' : undefined}
                        className="flex items-center gap-3 rounded-lg px-4 py-3 text-sm font-semibold hover:bg-blue-300/10 aria-[current=page]:bg-cobalt aria-[current=page]:text-white"
                    >
                        <Icon name={key} />
                        {t(key)}
                    </Link>
                ))}
            </nav>
            <Form method="post" action="/workspace/logout" className="mt-auto border-t border-current/20 pt-4">
                {({ processing }) => (
                    <button
                        disabled={processing}
                        className="flex items-center gap-3 rounded-lg p-3 text-sm hover:bg-blue-300/10"
                    >
                        <Icon name="out" />
                        {t('closeWorkspace')}
                    </button>
                )}
            </Form>
        </>
    );
}

export function CompanySwitcher({ data, close }: { data: Props; close?: () => void }) {
    const { companies, current, t } = data;
    const [q, setQ] = useState('');
    const filtered = companies.filter((c) => (c.name + ' ' + c.code).toLowerCase().includes(q.trim().toLowerCase()));
    return (
        <>
            <input
                className="control mb-3"
                type="search"
                value={q}
                onChange={(e) => setQ(e.target.value)}
                aria-label={t('search')}
                placeholder={t('search')}
            />
            <Form action="/workspace/company" method="post" onSuccess={close}>
                {({ processing, errors }) => (
                    <>
                        {filtered.map((c) => (
                            <button
                                type="submit"
                                key={c.id}
                                name="company"
                                value={c.id}
                                disabled={processing}
                                aria-current={c.id === current}
                                className="flex w-full items-center gap-3 rounded-lg p-3 text-left hover:bg-surface-muted aria-[current=true]:bg-blue-50 aria-[current=true]:text-primary"
                            >
                                <span className="min-w-0 flex-1 wrap-anywhere">
                                    <strong>{c.name}</strong>
                                    <span className="block text-sm">
                                        {c.code} · {c.currency}
                                    </span>
                                </span>
                                {c.id === current && <Icon name="check" />}
                            </button>
                        ))}
                        {!filtered.length && <p role="status">{t('empty')}</p>}
                        {errors.company && <p role="alert">{t('chooseError')}</p>}
                    </>
                )}
            </Form>
        </>
    );
}

export function AppLayout({
    data,
    locale,
    toggle,
    children,
}: {
    data: Props;
    locale: Locale;
    toggle: () => void;
    children: ReactNode;
}) {
    const { name, account, companies, current, t, view } = data;
    const [modal, setModal] = useState<'menu' | 'company' | 'account' | null>(null);
    const active = companies.find((c) => c.id === current);
    const close = () => setModal(null);
    return (
        <div className="shell" lang={locale}>
            <Head title={t(view) + ' · ' + name} />
            <a
                className="sr-only focus:not-sr-only focus:fixed focus:top-3 focus:left-3 focus:z-50 focus:bg-white focus:p-3"
                href="#main"
            >
                {t('skip')}
            </a>
            <aside className="fixed inset-y-0 left-0 hidden w-64 flex-col bg-sidebar px-5 py-6 text-blue-50 lg:flex">
                <div className="mb-9 flex items-center gap-3 px-2 text-xl font-bold tracking-tight text-white">
                    <svg width="32" height="32" viewBox="0 0 32 32" fill="none" strokeWidth="5" aria-hidden="true">
                        <path stroke="currentColor" d="M4 3v14a12 12 0 0 0 24 0V3" />
                        <path stroke="currentColor" className="text-blue-300" d="M12 3v14a4 4 0 0 0 8 0V3" />
                    </svg>
                    Universal ERP
                </div>
                <Sidebar data={data} />
            </aside>
            <div className="lg:pl-64">
                <header className="flex h-18 items-center gap-3 border-b border-line bg-white px-4 sm:px-8 xl:px-12">
                    <IconButton
                        className="rounded-md p-2 lg:hidden"
                        label={t('menu')}
                        icon="menu"
                        onClick={() => setModal('menu')}
                    />
                    <nav aria-label={t('workspace')} className="hidden min-w-0 items-center gap-3 text-sm md:flex">
                        <span className="truncate text-text-muted">{name}</span>
                        <Icon name="right" size={14} />
                        <span className="shrink-0 font-semibold">{t(view)}</span>
                    </nav>
                    <button
                        onClick={toggle}
                        className="ml-auto flex shrink-0 items-center gap-2 rounded-lg px-2 py-2 text-sm font-semibold hover:bg-surface-muted"
                        lang={locale === 'id' ? 'en' : 'id'}
                    >
                        <Icon name="globe" size={17} />
                        {locale === 'id' ? 'English' : 'Bahasa Indonesia'}
                    </button>
                    <button
                        type="button"
                        aria-haspopup="dialog"
                        onClick={() => setModal('account')}
                        className="flex min-w-0 items-center gap-3 border-l border-line pl-3 sm:pl-5"
                    >
                        <span
                            aria-hidden="true"
                            className="grid size-9 shrink-0 place-items-center rounded-full bg-blue-100 text-sm font-bold text-cobalt-dark"
                        >
                            {account
                                .split(/\s+/)
                                .slice(0, 2)
                                .map((n) => n[0])
                                .join('')
                                .toUpperCase()}
                        </span>
                        <span className="max-w-44 truncate text-sm font-semibold max-sm:sr-only">{account}</span>
                        <span className="hidden sm:block">
                            <Icon name="down" size={15} />
                        </span>
                    </button>
                </header>
                <main id="main" tabIndex={-1} className="mx-auto max-w-[1320px] px-4 py-6 sm:px-8 sm:py-9 xl:px-12">
                    <div className="mb-6 flex flex-wrap items-center justify-between gap-4">
                        <h1 className="text-3xl font-bold tracking-tight">{t(view)}</h1>
                        {active && (
                            <Button variant="plain" onClick={() => setModal('company')} aria-haspopup="dialog">
                                <Icon name="business_unit" />
                                <span className="max-w-48 truncate">
                                    {active && view !== 'overview' ? active.name : t('switchCompany')}
                                </span>
                                <Icon name="down" size={16} />
                            </Button>
                        )}
                    </div>
                    {children}
                </main>
            </div>
            {modal === 'menu' && (
                <Dialog title={t('menu')} t={t} onClose={close}>
                    <div className="flex min-h-80 flex-col">
                        <Sidebar data={data} />
                    </div>
                </Dialog>
            )}
            {modal === 'company' && (
                <Dialog title={t('chooseCompany')} t={t} onClose={close}>
                    <CompanySwitcher data={data} close={close} />
                </Dialog>
            )}
            {modal === 'account' && (
                <Dialog title={t('account')} t={t} onClose={close}>
                    <p className="font-bold wrap-anywhere">{account}</p>
                    <p className="mb-6 text-sm wrap-anywhere text-text-muted">{name}</p>
                    <a href={data.selector} className="flex items-center gap-3 py-3 font-semibold text-primary">
                        <Icon name="swap" />
                        {t('switchWorkspace')}
                    </a>
                    <Form method="post" action="/workspace/logout">
                        {({ processing }) => (
                            <Button variant="plain" type="submit" busy={processing} className="mt-4 w-full">
                                <Icon name="out" />
                                {t('closeWorkspace')}
                            </Button>
                        )}
                    </Form>
                </Dialog>
            )}
        </div>
    );
}
