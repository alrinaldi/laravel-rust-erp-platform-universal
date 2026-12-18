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
        <Identity
            title={
                enrolling ? ['Siapkan autentikator', 'Set up an authenticator'] : ['Verifikasi masuk', 'Verify sign-in']
            }
        >
            {(id) => (
                <>
                    {enrolling && ready && (
                        <section className="mb-6 space-y-4">
                            <p>
                                {id
                                    ? 'Tambahkan akun di aplikasi autentikator dengan kunci berikut. Pilih kode berbasis waktu.'
                                    : 'Add an account in your authenticator app using this key. Choose time-based codes.'}
                            </p>
                            <code className="block rounded-md bg-white p-3 text-center text-sm select-all wrap-anywhere">
                                {setupKey}
                            </code>
                            <h2 className="font-semibold">
                                {id ? 'Simpan 10 kode pemulihan' : 'Save your 10 recovery codes'}
                            </h2>
                            <p className="text-sm">
                                {id
                                    ? 'Simpan secara terpisah di tempat aman sebelum melanjutkan. Tiap kode hanya bisa dipakai sekali jika perangkat hilang.'
                                    : 'Save these separately somewhere safe before continuing. Each code works once if you lose your device.'}
                            </p>
                            <pre className="rounded-md bg-white p-3 text-center text-sm leading-6 whitespace-pre-wrap select-all wrap-anywhere">
                                {recoveryCodes.join('\n')}
                            </pre>
                        </section>
                    )}
                    {enrolling && !ready ? (
                        <p role="alert">
                            {id
                                ? 'Masuk ulang untuk menyiapkan autentikator.'
                                : 'Sign in again to set up your authenticator.'}
                        </p>
                    ) : (
                        <Form action="/auth/mfa" method="post" className="space-y-5" resetOnError resetOnSuccess>
                            {({ processing, hasErrors }) => (
                                <>
                                    <label className="block font-medium">
                                        {enrolling
                                            ? id
                                                ? 'Kode 6 digit dari aplikasi'
                                                : '6-digit app code'
                                            : id
                                              ? 'Kode autentikator atau kode pemulihan'
                                              : 'Authenticator or recovery code'}
                                        <input
                                            name="password"
                                            type="password"
                                            autoComplete="one-time-code"
                                            inputMode={enrolling ? 'numeric' : 'text'}
                                            required
                                            maxLength={enrolling ? 6 : 32}
                                            className="mt-2 block w-full rounded-md border border-slate-400 bg-white p-3"
                                        />
                                    </label>
                                    {hasErrors && (
                                        <p role="alert" className="text-red-800">
                                            {id
                                                ? 'Kode tidak valid atau sudah dipakai. Coba kode baru.'
                                                : 'Invalid or used code. Try a new code.'}
                                        </p>
                                    )}
                                    <button
                                        disabled={processing}
                                        className="w-full rounded-md bg-[#08665f] py-3 font-semibold text-white hover:bg-teal-900"
                                    >
                                        {processing ? (id ? 'Memeriksa…' : 'Checking…') : id ? 'Verifikasi' : 'Verify'}
                                    </button>
                                </>
                            )}
                        </Form>
                    )}
                    <Form action="/auth/logout" method="post">
                        {({ processing }) => (
                            <button disabled={processing} className="mt-5 py-2 underline underline-offset-4">
                                {id ? 'Batalkan dan kembali' : 'Cancel and return'}
                            </button>
                        )}
                    </Form>
                </>
            )}
        </Identity>
    );
}
