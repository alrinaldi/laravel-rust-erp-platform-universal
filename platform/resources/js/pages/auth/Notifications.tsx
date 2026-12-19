import { Form, Head } from '@inertiajs/react';
import { Alert, Button, Field, Link, Select, Toast } from '../../components/ui';
import { type Locale, useLocale } from '../../lib/i18n';

type Props = {
    company: string;
    name: string;
    locale: Locale;
    preferences: { enabled: boolean; locale: Locale | null; lock_version: number };
    messages: {
        id: string;
        resource_id: string;
        locale: Locale;
        message: string;
        created_at: string;
        read: boolean;
    }[];
    before: string | null;
    next: string | null;
};
const inbox = '/workspace/notifications';
export default function Notifications({ company, name, locale: fallback, preferences, messages, before, next }: Props) {
    const { locale, t } = useLocale(fallback);
    const id = locale === 'id';
    const title = id ? 'Notifikasi dokumen' : 'Document notifications';
    const date = new Intl.DateTimeFormat(id ? 'id-ID' : 'en-GB', { dateStyle: 'medium', timeStyle: 'short' });
    return (
        <main className="mx-auto max-w-5xl px-4 py-8 sm:px-8">
            <Head title={title} />
            <Link href="/workspace/home">← {t('overview')}</Link>
            <h1 className="mt-6 text-2xl font-bold">{title}</h1>
            <p className="mb-6 text-text-muted wrap-anywhere">{name}</p>
            <div className="grid items-start gap-6 md:grid-cols-[1fr_18rem]">
                <section className="panel min-w-0 p-5" aria-label={title}>
                    {!messages.length && <p>{id ? 'Belum ada notifikasi.' : 'No notifications yet.'}</p>}
                    <ul className="divide-y divide-current/10">
                        {messages.map((item) => (
                            <li key={item.id} className="space-y-2 py-4 first:pt-0 last:pb-0">
                                <time className="text-sm text-text-muted" dateTime={item.created_at}>
                                    {date.format(new Date(item.created_at))}
                                </time>
                                <p lang={item.locale} className={item.read ? '' : 'font-semibold'}>
                                    {item.message}
                                </p>
                                <p className="font-mono text-xs text-text-muted wrap-anywhere">{item.resource_id}</p>
                                {item.read ? (
                                    <p className="text-sm text-text-muted">{id ? 'Dibaca' : 'Read'}</p>
                                ) : (
                                    <Form action={inbox + '/read'} method="post" options={{ preserveScroll: true }}>
                                        {({ processing, errors }) => (
                                            <>
                                                <input type="hidden" name="company" value={company} />
                                                <input type="hidden" name="id" value={item.id} />
                                                <Button type="submit" variant="plain" busy={processing}>
                                                    {id ? 'Tandai dibaca' : 'Mark as read'}
                                                </Button>
                                                {Object.keys(errors).length > 0 && <Alert>{t('invalid')}</Alert>}
                                            </>
                                        )}
                                    </Form>
                                )}
                            </li>
                        ))}
                    </ul>
                    {(before || next) && (
                        <nav className="mt-5 flex justify-between">
                            {before && <Link href={inbox}>{id ? 'Terbaru' : 'Newest'}</Link>}
                            {next && <Link href={inbox + '?before=' + next}>{id ? 'Lebih lama' : 'Older'}</Link>}
                        </nav>
                    )}
                </section>
                <Form key={company} className="panel p-5" method="post" action={inbox + '/preferences'}>
                    {({ processing, errors, recentlySuccessful }) => (
                        <div className="grid gap-4">
                            <h2 className="text-lg font-semibold">{id ? 'Preferensi' : 'Preferences'}</h2>
                            <input type="hidden" name="company" value={company} />
                            <input type="hidden" name="lock_version" value={preferences.lock_version} />
                            <Field label={id ? 'Notifikasi baru' : 'New notifications'}>
                                {(field) => (
                                    <Select {...field} name="enabled" defaultValue={preferences.enabled ? 'on' : 'off'}>
                                        <option value="on">{id ? 'Aktif' : 'On'}</option>
                                        <option value="off">{id ? 'Nonaktif' : 'Off'}</option>
                                    </Select>
                                )}
                            </Field>
                            <Field label={t('language')}>
                                {(field) => (
                                    <Select {...field} name="locale" defaultValue={preferences.locale ?? 'inherit'}>
                                        <option value="inherit">{id ? 'Ikuti perusahaan' : 'Company default'}</option>
                                        <option value="id">Bahasa Indonesia</option>
                                        <option value="en">English</option>
                                    </Select>
                                )}
                            </Field>
                            <Button type="submit" busy={processing}>
                                {t('save')}
                            </Button>
                            {Object.keys(errors).length > 0 && <Alert>{t('invalid')}</Alert>}
                            {recentlySuccessful && <Toast>{t('saved')}</Toast>}
                        </div>
                    )}
                </Form>
            </div>
        </main>
    );
}
