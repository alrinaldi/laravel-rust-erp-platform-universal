import { Form, Link } from '@inertiajs/react';
import Identity from '../../layouts/Identity';

const field = 'mt-2 block w-full rounded-md border border-blue-line bg-white px-3 py-3 font-normal';

export default function Login({ status }: { status?: string }) {
    return (
        <Identity title={'authSignIn'}>
            {(t) => (
                <Form action="/auth/login" method="post" className="space-y-6" resetOnError={['password']}>
                    {({ processing, hasErrors }) => (
                        <>
                            {status === 'identity.password_changed' && (
                                <p role="status">{t('authPasswordSavedPleaseSignIn')}</p>
                            )}
                            <label className="block font-medium">
                                {t('authEmail')}
                                <input
                                    className={field}
                                    type="email"
                                    required
                                    maxLength={254}
                                    autoComplete="username"
                                    name="email"
                                />
                            </label>
                            <label className="block font-medium">
                                {t('authPassword')}
                                <input
                                    className={field}
                                    type="password"
                                    required
                                    autoComplete="current-password"
                                    name="password"
                                />
                            </label>
                            <label className="flex items-center gap-3 text-sm">
                                <input type="checkbox" name="enroll" value="true" className="size-4 accent-cobalt" />
                                {t('authSetUpTwoStepVerification')}
                            </label>
                            {hasErrors && <p role="alert">{t('authSignInFailedCheckYour')}</p>}
                            <button
                                className="w-full rounded-md bg-cobalt py-3 font-semibold text-white hover:bg-cobalt-dark"
                                disabled={processing}
                            >
                                {processing ? t('authChecking') : t('authSignIn')}
                            </button>
                            <Link className="block underline" href="/auth/forgot">
                                {t('authForgotPassword')}
                            </Link>
                        </>
                    )}
                </Form>
            )}
        </Identity>
    );
}
