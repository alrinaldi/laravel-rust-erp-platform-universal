import { Form, Link } from '@inertiajs/react';
import Identity from '../../layouts/Identity';

const field = 'mt-2 block w-full rounded-md border border-slate-400 bg-white p-3';
export default function Reset() {
    return (
        <Identity title={['Atur kata sandi', 'Set password']}>
            {(id) => (
                <>
                    <p className="mb-6">
                        {id
                            ? 'Jika email terdaftar, kode akan dikirim ke kotak masuk. Pakai kode terbaru dalam 30 menit.'
                            : 'If your email is registered, look for a code in your inbox. Use the latest code within 30 minutes.'}
                    </p>
                    <Form
                        method="post"
                        action="/auth/reset"
                        resetOnError={['password', 'password_confirmation']}
                        className="space-y-4"
                    >
                        {({ processing, hasErrors }) => (
                            <>
                                <label className="block">
                                    Email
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
                                    {id ? 'Kode dari email' : 'Email code'}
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
                                    {id ? 'Kata sandi baru' : 'New password'}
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
                                    {id
                                        ? 'Minimal 12 karakter, maksimal 72 byte. Hindari kata sandi umum.'
                                        : 'Use at least 12 characters and at most 72 bytes. Avoid common passwords.'}
                                </p>
                                <label className="block">
                                    {id ? 'Ulangi kata sandi' : 'Confirm password'}
                                    <input
                                        className={field}
                                        type="password"
                                        required
                                        name="password_confirmation"
                                        autoComplete="new-password"
                                    />
                                </label>
                                {hasErrors && (
                                    <p role="alert" className="text-red-800">
                                        {id
                                            ? 'Periksa email, kode terbaru, dan kedua isian kata sandi.'
                                            : 'Check your email, latest code and both password fields.'}
                                    </p>
                                )}
                                <button
                                    disabled={processing}
                                    className="w-full rounded-md bg-[#08665f] py-3 font-semibold text-white hover:bg-teal-900"
                                >
                                    {id ? 'Simpan kata sandi' : 'Save password'}
                                </button>
                            </>
                        )}
                    </Form>
                    <Link className="mt-6 block underline" href="/auth/forgot">
                        {id ? 'Minta kode baru' : 'Request a new code'}
                    </Link>
                </>
            )}
        </Identity>
    );
}
