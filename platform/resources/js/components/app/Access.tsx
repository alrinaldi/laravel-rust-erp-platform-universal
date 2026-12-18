import { useForm } from '@inertiajs/react';
import { useState } from 'react';
import type { Translator } from '../../lib/i18n';
import type { WorkspaceProps, Role } from '../../types/workspace';
import {
    Alert,
    Button,
    ConfirmDialog,
    DataTable,
    Field,
    FormSection,
    FormActions,
    Select,
    TextInput,
    Toast,
} from '../ui';

export function Access({
    company,
    t,
    delegation,
    assignments,
}: Pick<WorkspaceProps, 'delegation' | 'assignments'> & { company: string; t: Translator }) {
    const [confirm, setConfirm] = useState(false);
    const { data, setData, post, reset, processing, errors, recentlySuccessful } = useForm({
        company,
        email: '',
        site: delegation[0].site ?? '',
        role: delegation[0].roles[0],
        action: '',
    });
    const selected = delegation.find((d) => (d.site ?? '') === data.site);
    const send = () => {
        setConfirm(false);
        post('/workspace/roles', { onSuccess: () => reset('email', 'action') });
    };
    return (
        <div className="grid items-start gap-6 xl:grid-cols-[minmax(340px,420px)_1fr]">
            <form
                className="panel p-6"
                onSubmit={(e) => {
                    e.preventDefault();
                    if (data.action === 'revoke') setConfirm(true);
                    else send();
                }}
            >
                <FormSection title={t('changeRole')}>
                    <Field label={t('member')} error={errors.email ? t('accessError') : undefined}>
                        {(field) => (
                            <TextInput
                                {...field}
                                name="email"
                                type="email"
                                value={data.email}
                                onChange={(e) => setData('email', e.target.value)}
                                required
                                autoComplete="off"
                                maxLength={254}
                            />
                        )}
                    </Field>
                    <Field label={t('scope')}>
                        {(field) => (
                            <Select
                                {...field}
                                value={data.site}
                                onChange={(e) => {
                                    const site = e.target.value;
                                    const scope = delegation.find((d) => (d.site ?? '') === site);
                                    if (scope) setData({ ...data, site, role: scope.roles[0] });
                                }}
                            >
                                {delegation.map((d) => (
                                    <option key={d.site ?? ''} value={d.site ?? ''}>
                                        {d.site ?? t('allCompany')}
                                    </option>
                                ))}
                            </Select>
                        )}
                    </Field>
                    <Field label={t('role')}>
                        {(field) => (
                            <Select
                                {...field}
                                value={data.role}
                                onChange={(e) => setData('role', e.target.value as Role)}
                            >
                                {selected?.roles.map((r) => (
                                    <option key={r} value={r}>
                                        {t(r)}
                                    </option>
                                ))}
                            </Select>
                        )}
                    </Field>
                    <Field label={t('action')}>
                        {(field) => (
                            <Select
                                {...field}
                                required
                                value={data.action}
                                onChange={(e) => setData('action', e.target.value)}
                            >
                                <option value="" disabled>
                                    {t('chooseAction')}
                                </option>
                                <option value="grant">{t('grant')}</option>
                                <option value="revoke">{t('revoke')}</option>
                            </Select>
                        )}
                    </Field>
                    {Object.keys(errors).length > 0 && !errors.email && <Alert>{t('accessError')}</Alert>}
                    <FormActions>
                        <Button type="submit" busy={processing}>
                            {t('save')}
                        </Button>
                    </FormActions>
                    {recentlySuccessful && <Toast>{t('saved')}</Toast>}
                </FormSection>
                {confirm && (
                    <ConfirmDialog title={t('confirmRevoke')} t={t} onClose={() => setConfirm(false)} onConfirm={send}>
                        {data.email} · {t(data.role)} · {data.site || t('allCompany')}
                    </ConfirmDialog>
                )}
            </form>
            {assignments && (
                <section className="panel overflow-hidden">
                    <h2 className="p-6 text-lg font-bold">{t('assignments')}</h2>
                    <DataTable
                        t={t}
                        headers={[t('user'), t('role'), t('scope')]}
                        label={t('assignments')}
                        empty={assignments.length ? undefined : t('empty')}
                    >
                        {assignments.map((row) => (
                            <tr key={JSON.stringify(row)}>
                                <td>#{row.user}</td>
                                <td>{t(row.role)}</td>
                                <td>{row.site ?? t('allCompany')}</td>
                            </tr>
                        ))}
                    </DataTable>
                </section>
            )}
        </div>
    );
}
