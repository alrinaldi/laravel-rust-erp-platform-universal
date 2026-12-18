import { Form } from '@inertiajs/react';
import Identity from '../../layouts/Identity';

const field = 'mt-2 block w-full rounded-md border border-slate-400 bg-white px-3 py-3 font-normal';

export default function Login() {
    return (
        <Identity title={['Masuk', 'Sign in']}>
            {(id) => (
                <Form action="/auth/login" method="post" className="space-y-6" resetOnError={['password']}>
                    {({ processing, hasErrors }) => (
                        <>
                            <label className="block font-medium">
                                Email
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
                                {id ? 'Kata sandi' : 'Password'}
                                <input
                                    className={field}
                                    type="password"
                                    required
                                    autoComplete="current-password"
                                    name="password"
                                />
                            </label>
                            <label className="flex items-center gap-3 text-sm">
                                <input type="checkbox" name="enroll" value="true" className="size-4 accent-teal-800" />
                                {id ? 'Siapkan verifikasi dua langkah' : 'Set up two-step verification'}
                            </label>
                            {hasErrors && (
                                <p role="alert" className="text-red-800">
                                    {id
                                        ? 'Gagal masuk. Periksa email dan kata sandi atau hubungi admin.'
                                        : 'Sign-in failed. Check your email and password or contact your administrator.'}
                                </p>
                            )}
                            <button
                                className="w-full rounded-md bg-[#08665f] py-3 font-semibold text-white hover:bg-teal-900"
                                disabled={processing}
                            >
                                {processing ? (id ? 'Memeriksa…' : 'Checking…') : id ? 'Masuk' : 'Sign in'}
                            </button>
                        </>
                    )}
                </Form>
            )}
        </Identity>
    );
}
