import { Settings } from '../../components/app/Settings';
import { Form } from '@inertiajs/react';
import { useState } from 'react';
import { AppLayout, CompanySwitcher, address } from '../../components/app/AppLayout';
import { Campus } from '../../components/app/Campus';
import { Access } from '../../components/app/Access';
import { Icon } from '../../components/ui/Icon';
import {
    Badge,
    Button,
    DataTable,
    Dialog,
    FilterBar,
    IconButton,
    Link,
    Pagination,
    Select,
    TextInput,
} from '../../components/ui';
import { formatBusinessDate, useLocale, type Translator } from '../../lib/i18n';
import type { Company, Unit, WorkspaceProps } from '../../types/workspace';

function CompanyBanner({
    company,
    t,
    available,
    date,
}: {
    date: string | null;
    company?: Company;
    t: Translator;
    available: boolean;
}) {
    return (
        <section className="company-banner mb-7 flex min-h-52 items-center px-6 py-8 sm:px-9">
            <Campus />
            <div className="min-w-0 md:w-[52%]">
                <div className="mb-3 flex items-center gap-2 text-sm font-semibold text-cobalt-dark">
                    <Icon name="business_unit" size={18} />
                    {t(company ? 'activeCompany' : 'company')}
                </div>
                <h2 className="text-2xl leading-tight font-bold tracking-tight wrap-anywhere text-navy sm:text-3xl">
                    {company ? company.name : t(available ? 'chooseCompany' : 'workspace')}
                </h2>
                {company ? (
                    <div className="mt-5 flex flex-wrap items-center gap-x-5 gap-y-2 text-sm font-medium text-navy">
                        <span className="rounded-md border border-blue-200 bg-white/75 px-2 py-1 font-mono text-xs font-semibold wrap-anywhere">
                            {company.code}
                        </span>
                        <span className="flex items-center gap-2">
                            <Icon name="currency" size={17} />
                            <span className="sr-only">{t('currency')}</span>
                            {company.currency}
                        </span>
                        <span className="flex min-w-0 items-center gap-2 wrap-anywhere">
                            <Icon name="clock" size={17} />
                            <span className="sr-only">{t('timezone')}</span>
                            {company.timezone}
                        </span>
                        {date && (
                            <span>
                                {t('businessDate')} · {date}
                            </span>
                        )}
                    </div>
                ) : (
                    <p className="mt-3 max-w-md text-text-muted">{t(available ? 'chooseHint' : 'noAccess')}</p>
                )}
            </div>
        </section>
    );
}

const colors = {
    site: 'bg-teal-50 text-teal-800',
    warehouse: 'bg-amber-50 text-amber-800',
    business_unit: 'bg-blue-50 text-primary',
    department: 'bg-violet-50 text-violet-800',
};
const indent = ['', 'sm:pl-5', 'sm:pl-10', 'sm:pl-14', 'sm:pl-16'];

function Directory({ data }: { data: WorkspaceProps & { t: Translator } }) {
    const { view, units, page, pages, total, q, sort, t } = data;
    const full = view === 'organization';
    const [unit, setUnit] = useState<Unit | null>(null);
    return (
        <section className="panel unit-table overflow-hidden">
            <div className="flex flex-wrap items-center justify-between gap-3 px-5 py-5 sm:px-6">
                <h2 className="flex items-center gap-3 text-lg font-bold tracking-tight">
                    {t('units')}
                    <Badge>{total}</Badge>
                </h2>
                {!full && (
                    <Link
                        href={address('organization')}
                        className="inline-flex items-center gap-2 text-sm font-semibold text-primary hover:underline"
                    >
                        {t('allUnits')}
                        <Icon name="arrow" size={17} />
                    </Link>
                )}
            </div>
            {full && (
                <Form
                    method="get"
                    action="/workspace/home"
                    key={JSON.stringify([q, sort])}
                    className="border-t border-line"
                >
                    {({ processing }) => (
                        <FilterBar>
                            <input type="hidden" name="view" value="organization" />
                            <div className="min-w-40 flex-1">
                                <TextInput
                                    type="search"
                                    aria-label={t('search')}
                                    name="q"
                                    defaultValue={q}
                                    maxLength={100}
                                    placeholder={t('search')}
                                />
                            </div>
                            <div>
                                <Select aria-label={t('sort')} name="sort" defaultValue={sort}>
                                    <option value="tree">{t('tree')}</option>
                                    <option value="name">{t('unit')}</option>
                                    <option value="code">{t('code')}</option>
                                </Select>
                            </div>
                            <Button type="submit" busy={processing}>
                                <Icon name="search" size={16} />
                                {t('submitSearch')}
                            </Button>
                            {(q || sort !== 'tree') && <Link href={address('organization')}>{t('reset')}</Link>}
                        </FilterBar>
                    )}
                </Form>
            )}
            <DataTable
                t={t}
                label={t('units')}
                headers={[t('unit'), t('code'), t('kind'), t('version'), t('details')]}
                empty={units.length ? undefined : t(q ? 'emptyResults' : 'emptyUnits')}
            >
                {units.map((row) => (
                    <tr key={row.code}>
                        <td>
                            <div
                                className={`flex items-center gap-2 sm:gap-3 ${!q && sort === 'tree' ? indent[Math.min(4, row.depth)] : ''}`}
                            >
                                {row.depth > 0 && !q && sort === 'tree' && (
                                    <span
                                        aria-hidden="true"
                                        className="hidden h-4 w-3 shrink-0 self-start rounded-bl border-b border-l border-blue-line sm:block"
                                    />
                                )}
                                <span
                                    className={`grid size-9 shrink-0 place-items-center rounded-lg ${colors[row.kind]}`}
                                >
                                    <Icon name={row.kind} />
                                </span>
                                <div className="min-w-0">
                                    <span className="font-semibold">{row.name}</span>
                                    <span className="sr-only">
                                        {' '}
                                        · {t('level')} {row.depth + 1}
                                    </span>
                                    <span className="block text-xs text-text-muted sm:hidden">{t(row.kind)}</span>
                                </div>
                            </div>
                        </td>
                        <td className="font-mono text-xs text-text-muted">{row.code}</td>
                        <td>{t(row.kind)}</td>
                        <td className="text-text-muted tabular-nums">{row.lock_version}</td>
                        <td>
                            <IconButton
                                icon="right"
                                className="rounded-lg p-2 text-text-muted hover:bg-blue-100 hover:text-primary"
                                label={t('details') + ' · ' + row.name}
                                onClick={() => setUnit(row)}
                            />
                        </td>
                    </tr>
                ))}
            </DataTable>
            <Pagination
                page={page}
                pages={pages}
                t={t}
                href={(n) => address('organization') + '&' + new URLSearchParams({ page: String(n), q, sort })}
            />
            {unit && (
                <Dialog t={t} title={t('details')} onClose={() => setUnit(null)}>
                    <h3 className="mb-5 text-lg font-semibold wrap-anywhere">{unit.name}</h3>
                    <dl className="grid grid-cols-2 gap-3 text-sm wrap-anywhere">
                        <dt>{t('code')}</dt>
                        <dd>{unit.code}</dd>
                        <dt>{t('kind')}</dt>
                        <dd>{t(unit.kind)}</dd>
                        <dt>{t('level')}</dt>
                        <dd>{unit.depth + 1}</dd>
                        <dt>{t('version')}</dt>
                        <dd>{unit.lock_version}</dd>
                    </dl>
                </Dialog>
            )}
        </section>
    );
}
export default function Workspace(props: WorkspaceProps) {
    const { locale, t, toggle } = useLocale(props.locale);
    const data = { ...props, t };
    const active = props.companies.find((c) => c.id === props.current);
    return (
        <AppLayout data={data} locale={locale} toggle={toggle}>
            {props.view === 'overview' && props.can_manage_documents && (
                <div className="mb-4">
                    <Link href="/workspace/notifications">
                        {locale === 'id' ? 'Notifikasi dokumen' : 'Document notifications'}
                    </Link>
                </div>
            )}
            {props.view === 'overview' && (
                <CompanyBanner
                    date={props.business_date && formatBusinessDate(props.business_date, locale)}
                    t={t}
                    company={active}
                    available={props.companies.length > 0}
                />
            )}
            {!active && props.companies.length > 0 && (
                <section aria-label={t('chooseCompany')} className="panel p-5 sm:p-6">
                    <CompanySwitcher data={data} />
                </section>
            )}
            {active &&
                (props.view === 'settings' && props.settings ? (
                    <Settings company={active} key={active.id} settings={props.settings} t={t} locale={locale} />
                ) : props.view === 'access' ? (
                    <Access
                        t={t}
                        delegation={props.delegation}
                        assignments={props.assignments}
                        company={active.id}
                        key={active.id}
                    />
                ) : (
                    <Directory data={data} key={active.id} />
                ))}
        </AppLayout>
    );
}
