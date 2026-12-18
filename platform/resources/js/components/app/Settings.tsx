import { Form } from '@inertiajs/react';
import type { Locale, Translator } from '../../lib/i18n';
import { formatMoney, formatQuantity } from '../../lib/money';
import type { Company, WorkspaceProps } from '../../types/workspace';
import { Alert, Button, Field, FormActions, FormSection, Select, Toast } from '../ui';

const languages = { id: 'Bahasa Indonesia', en: 'English' };
export function Settings({
    company,
    settings,
    locale,
    t,
}: {
    company: Company;
    settings: NonNullable<WorkspaceProps['settings']>;
    locale: Locale;
    t: Translator;
}) {
    const { policy, example, zones, currencies, tenant_locale } = settings;
    return (
        <div className="grid items-start gap-6 lg:grid-cols-2">
            <Form className="panel min-w-0 p-6" method="post" action="/workspace/settings">
                {({ processing, errors, recentlySuccessful }) => (
                    <>
                        <input type="hidden" name="company" value={company.id} />
                        <input type="hidden" name="lock_version" value={company.lock_version} />
                        <FormSection title={company.name}>
                            <Field label={t('language')}>
                                {(field) => (
                                    <Select
                                        {...field}
                                        name="locale"
                                        defaultValue={company.locale ?? 'inherit'}
                                        required
                                    >
                                        <option value="inherit">
                                            {t('inherit')} · {languages[tenant_locale]}
                                        </option>
                                        <option value="id">{languages.id}</option>
                                        <option value="en">{languages.en}</option>
                                    </Select>
                                )}
                            </Field>
                            <Field label={t('timezone')}>
                                {(field) => (
                                    <Select {...field} name="timezone" defaultValue={company.timezone} required>
                                        {!zones.includes(company.timezone) && <option>{company.timezone}</option>}
                                        {zones.map((zone) => (
                                            <option key={zone}>{zone}</option>
                                        ))}
                                    </Select>
                                )}
                            </Field>
                            <Field label={t('currency')}>
                                {(field) => (
                                    <Select {...field} name="currency" defaultValue={policy?.code ?? ''} required>
                                        {!policy && (
                                            <option value="" disabled>
                                                {company.currency}
                                            </option>
                                        )}
                                        {currencies.map((code) => (
                                            <option key={code}>{code}</option>
                                        ))}
                                    </Select>
                                )}
                            </Field>
                            {Object.keys(errors).length > 0 && <Alert>{t('invalid')}</Alert>}
                            <FormActions>
                                <Button type="submit" busy={processing}>
                                    {t('save')}
                                </Button>
                            </FormActions>
                            {recentlySuccessful && <Toast>{t('saved')}</Toast>}
                        </FormSection>
                    </>
                )}
            </Form>
            <section className="panel min-w-0 p-6">
                <h2 className="mb-5 text-lg font-bold">{t('currentPolicy')}</h2>
                {policy ? (
                    <dl className="grid grid-cols-[auto_1fr] gap-4 text-sm text-text-muted">
                        <dt>{t('currency')}</dt>
                        <dd className="text-right font-semibold text-navy">{policy.code}</dd>
                        <dt>{t('minorUnits')}</dt>
                        <dd className="text-right text-navy">{policy.minor_units}</dd>
                        <dt>{t('rounding')}</dt>
                        <dd className="text-right text-navy">{t(policy.rounding_mode)}</dd>
                        {example && (
                            <div className="col-span-2 rounded-lg bg-blue-50 p-4 text-navy">
                                <dt>{t('example')}</dt>
                                <dd className="mt-1 text-lg font-bold tabular-nums">
                                    {formatQuantity('1234.565', locale)} →{' '}
                                    {formatMoney(example, policy.code, locale, policy.minor_units)}
                                </dd>
                            </div>
                        )}
                    </dl>
                ) : (
                    <Alert>{t('unknownCurrency')}</Alert>
                )}
            </section>
        </div>
    );
}
