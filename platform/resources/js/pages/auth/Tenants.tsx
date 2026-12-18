import { Form } from '@inertiajs/react';
import Identity from '../../layouts/Identity';

interface Props {
    tenants: { slug: string; name: string }[];
    current: string | null;
}

export default function Tenants({ tenants, current }: Props) {
    return (
        <Identity title={['Pilih ruang kerja', 'Choose a workspace']}>
            {(id) => (
                <>
                    {!tenants.length && (
                        <p>
                            {id
                                ? 'Belum ada ruang kerja. Hubungi admin untuk meminta akses.'
                                : 'No workspaces yet. Contact your administrator to request access.'}
                        </p>
                    )}
                    {tenants.map(({ slug, name }) => (
                        <Form key={slug} method="post" action="/auth/tenants">
                            {({ processing }) => (
                                <>
                                    <input type="hidden" name="slug" value={slug} />
                                    <button
                                        disabled={processing}
                                        aria-current={current === slug}
                                        className="flex w-full items-center justify-between gap-4 border-t border-slate-300 px-2 py-4 text-left hover:bg-white aria-current:bg-teal-100"
                                    >
                                        <span className="min-w-0 wrap-anywhere font-semibold">
                                            {name}
                                            <span className="block text-sm font-normal text-slate-600">{slug}</span>
                                        </span>
                                        <span className="text-sm">
                                            {processing
                                                ? '…'
                                                : current === slug
                                                  ? id
                                                      ? 'Aktif'
                                                      : 'Current'
                                                  : id
                                                    ? 'Pilih'
                                                    : 'Select'}
                                        </span>
                                    </button>
                                </>
                            )}
                        </Form>
                    ))}
                    <Form method="post" action="/auth/logout">
                        {({ processing }) => (
                            <button disabled={processing} className="mt-8 py-2 underline underline-offset-4">
                                {id ? 'Keluar' : 'Sign out'}
                            </button>
                        )}
                    </Form>
                </>
            )}
        </Identity>
    );
}
