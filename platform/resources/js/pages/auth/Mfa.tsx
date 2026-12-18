import { Form, usePage } from '@inertiajs/react';
import Identity from '../../layouts/Identity';

export default function Mfa({ enrolling }: { enrolling: boolean }) {
    const { setupKey, recoveryCodes } = usePage().flash;
    const ready =
        typeof setupKey === 'string' &&
        Array.isArray(recoveryCodes) &&
        recoveryCodes.length === 10 &&
        recoveryCodes.every((code) => typeof code === 'string');
    return (
        <Identity title={enrolling ? 'authSetUpAnAuthenticator' : 'authVerifySignIn'}>
            {(t) => (
                <>
                    {enrolling && ready && (
                        <section className="mb-6 space-y-4">
                            <p>{t('authAddAnAccountInYour')}</p>
                            <code className="block rounded-md bg-white p-3 text-center text-sm select-all wrap-anywhere">
                                {setupKey}
                            </code>
                            <h2 className="font-semibold">{t('authSaveYourRecoveryCodes')}</h2>
                            <p className="text-sm">{t('authSaveTheseSeparatelySomewhereSafe')}</p>
                            <pre className="rounded-md bg-white p-3 text-center text-sm leading-6 whitespace-pre-wrap select-all wrap-anywhere">
                                {recoveryCodes.join('\n')}
                            </pre>
                        </section>
                    )}
                    {enrolling && !ready ? (
                        <p role="alert">{t('authSignInAgainToSet')}</p>
                    ) : (
                        <Form action="/auth/mfa" method="post" className="space-y-5" resetOnError resetOnSuccess>
                            {({ processing, hasErrors }) => (
                                <>
                                    <label className="block font-medium">
                                        {enrolling ? t('authDigitAppCode') : t('authAuthenticatorOrRecoveryCode')}
                                        <input
                                            name="password"
                                            type="password"
                                            autoComplete="one-time-code"
                                            inputMode={enrolling ? 'numeric' : 'text'}
                                            required
                                            maxLength={enrolling ? 6 : 32}
                                            className="mt-2 block w-full rounded-md border border-blue-line bg-white p-3"
                                        />
                                    </label>
                                    {hasErrors && <p role="alert">{t('authInvalidOrUsedCodeTry')}</p>}
                                    <button
                                        disabled={processing}
                                        className="w-full rounded-md bg-cobalt py-3 font-semibold text-white hover:bg-cobalt-dark"
                                    >
                                        {processing ? t('authChecking') : t('authVerify')}
                                    </button>
                                </>
                            )}
                        </Form>
                    )}
                    <Form action="/auth/logout" method="post">
                        {({ processing }) => (
                            <button disabled={processing} className="mt-5 py-2 underline underline-offset-4">
                                {t('authCancelAndReturn')}
                            </button>
                        )}
                    </Form>
                </>
            )}
        </Identity>
    );
}
