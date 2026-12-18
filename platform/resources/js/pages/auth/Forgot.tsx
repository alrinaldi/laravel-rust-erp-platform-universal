import { Form, Link } from '@inertiajs/react';
import Identity from '../../layouts/Identity';

export default function Forgot() {
    return (
        <Identity title={['Lupa kata sandi?', 'Forgot password?']}>
            {(id) => (
                <>
                    <Form method="post" action="/auth/forgot" className="space-y-5">
                        {({ processing, hasErrors }) => (
                            <>
                                <p>
                                    {id
                                        ? 'Masukkan email akun untuk meminta kode pengaturan ulang.'
                                        : 'Enter your account email to request a reset code.'}
                                </p>
                                <label className="block font-medium">
                                    Email
                                    <input
                                        name="email"
                                        type="email"
                                        required
                                        autoComplete="username"
                                        maxLength={254}
                                        className="mt-2 block w-full rounded-md border border-slate-400 bg-white p-3"
                                    />
                                </label>
                                {hasErrors && (
                                    <p role="alert" className="text-red-800">
                                        {id ? 'Periksa alamat email.' : 'Check your email address.'}
                                    </p>
                                )}
                                <button
                                    disabled={processing}
                                    className="w-full rounded-md bg-[#08665f] py-3 font-semibold text-white hover:bg-teal-900"
                                >
                                    {id ? 'Kirim kode' : 'Send code'}
                                </button>
                            </>
                        )}
                    </Form>
                    <Link className="mt-6 block underline" href="/auth/login">
                        {id ? 'Kembali ke halaman masuk' : 'Back to sign-in'}
                    </Link>
                </>
            )}
        </Identity>
    );
}
