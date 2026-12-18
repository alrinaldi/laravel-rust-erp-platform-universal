import { Form, Link } from '@inertiajs/react';
import Identity from '../../layouts/Identity';

export default function Forgot() {
    return (
        <Identity title={'authForgotPassword'}>
            {(t) => (
                <>
                    <Form method="post" action="/auth/forgot" className="space-y-5">
                        {({ processing, hasErrors }) => (
                            <>
                                <p>{t('authEnterYourAccountEmailTo')}</p>
                                <label className="block font-medium">
                                    {t('authEmail')}
                                    <input
                                        name="email"
                                        type="email"
                                        required
                                        autoComplete="username"
                                        maxLength={254}
                                        className="mt-2 block w-full rounded-md border border-blue-line bg-white p-3"
                                    />
                                </label>
                                {hasErrors && <p role="alert">{t('authCheckYourEmailAddress')}</p>}
                                <button
                                    disabled={processing}
                                    className="w-full rounded-md bg-cobalt py-3 font-semibold text-white hover:bg-cobalt-dark"
                                >
                                    {t('authSendCode')}
                                </button>
                            </>
                        )}
                    </Form>
                    <Link className="mt-6 block underline" href="/auth/login">
                        {t('authBackToSignIn')}
                    </Link>
                </>
            )}
        </Identity>
    );
}
