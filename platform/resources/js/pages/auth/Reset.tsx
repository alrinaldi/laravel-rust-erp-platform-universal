import { Form, Link } from '@inertiajs/react';
import Identity from '../../layouts/Identity';

const field = 'mt-2 block w-full rounded-md border border-blue-line bg-white p-3';
export default function Reset() {
    return (
        <Identity title={'authSetPassword'}>
            {(t) => (
                <>
                    <p className="mb-6">{t('authIfYourEmailIsRegistered')}</p>
                    <Form
                        method="post"
                        action="/auth/reset"
                        resetOnError={['password', 'password_confirmation']}
                        className="space-y-4"
                    >
                        {({ processing, hasErrors }) => (
                            <>
                                <label className="block">
                                    {t('authEmail')}
                                    <input
                                        className={field}
                                        type="email"
                                        required
                                        maxLength={254}
                                        name="email"
                                        autoComplete="username"
                                    />
                                </label>
                                <label className="block">
                                    {t('authEmailCode')}
                                    <input
                                        className={field}
                                        type="password"
                                        required
                                        name="current_password"
                                        autoComplete="one-time-code"
                                        maxLength={32}
                                    />
                                </label>
                                <label className="block">
                                    {t('authNewPassword')}
                                    <input
                                        className={field}
                                        type="password"
                                        required
                                        name="password"
                                        minLength={12}
                                        autoComplete="new-password"
                                        aria-describedby="rules"
                                    />
                                </label>
                                <p className="text-sm" id="rules">
                                    {t('authUseAtLeastCharactersAnd')}
                                </p>
                                <label className="block">
                                    {t('authConfirmPassword')}
                                    <input
                                        className={field}
                                        type="password"
                                        required
                                        name="password_confirmation"
                                        autoComplete="new-password"
                                    />
                                </label>
                                {hasErrors && <p role="alert">{t('authCheckYourEmailLatestCode')}</p>}
                                <button
                                    disabled={processing}
                                    className="w-full rounded-md bg-cobalt py-3 font-semibold text-white hover:bg-cobalt-dark"
                                >
                                    {t('authSavePassword')}
                                </button>
                            </>
                        )}
                    </Form>
                    <Link className="mt-6 block underline" href="/auth/forgot">
                        {t('authRequestANewCode')}
                    </Link>
                </>
            )}
        </Identity>
    );
}
