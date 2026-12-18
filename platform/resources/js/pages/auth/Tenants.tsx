import { Form } from '@inertiajs/react';
import Identity from '../../layouts/Identity';

interface Props {
    tenants: { slug: string; name: string; admin: boolean; required: boolean }[];
    current: string | null;
    verified: boolean;
}

export default function Tenants({ tenants, current, verified }: Props) {
    const selected = tenants.find((t) => t.slug === current);
    return (
        <Identity title={'authChooseAWorkspace'}>
            {(t) => (
                <>
                    {!tenants.length && <p>{t('authNoWorkspacesYetContactYour')}</p>}
                    {tenants.map(({ slug, name }) => (
                        <Form key={slug} method="post" action="/auth/tenants">
                            {({ processing }) => (
                                <>
                                    <input type="hidden" name="slug" value={slug} />
                                    <button
                                        disabled={processing}
                                        aria-current={current === slug}
                                        className="flex w-full items-center justify-between gap-4 border-t border-blue-200 px-2 py-4 text-left hover:bg-white aria-current:bg-blue-100 aria-current:text-cobalt-dark"
                                    >
                                        <span className="min-w-0 wrap-anywhere font-semibold">
                                            {name}
                                            <span className="block text-sm font-normal text-blue-900">{slug}</span>
                                        </span>
                                        <span className="text-sm">
                                            {processing ? '…' : current === slug ? t('authCurrent') : t('authSelect')}
                                        </span>
                                    </button>
                                </>
                            )}
                        </Form>
                    ))}
                    {selected && (
                        <Form method="post" action="/auth/open">
                            {({ processing }) => (
                                <button
                                    disabled={processing}
                                    className="mt-5 w-full rounded-md bg-cobalt py-3 font-semibold text-white hover:bg-cobalt-dark"
                                >
                                    {t('authOpenWorkspace')}
                                </button>
                            )}
                        </Form>
                    )}
                    {selected?.admin && (
                        <Form method="post" action="/auth/policy">
                            {({ processing }) => (
                                <>
                                    <input type="hidden" name="slug" value={selected.slug} />
                                    <input type="hidden" name="required" value={String(!selected.required)} />
                                    <button
                                        disabled={processing}
                                        className="mt-6 text-left underline underline-offset-4"
                                    >
                                        {selected.required
                                            ? t('authMakeMfaOptionalForRegular')
                                            : t('authRequireMfaForAllMembers')}
                                    </button>
                                </>
                            )}
                        </Form>
                    )}
                    {!verified && <p className="mt-5 text-sm">{t('authIfYourWorkspaceRequiresMfa')}</p>}
                    <Form method="post" action="/auth/logout">
                        {({ processing }) => (
                            <button disabled={processing} className="mt-8 py-2 underline underline-offset-4">
                                {t('authSignOut')}
                            </button>
                        )}
                    </Form>
                </>
            )}
        </Identity>
    );
}
