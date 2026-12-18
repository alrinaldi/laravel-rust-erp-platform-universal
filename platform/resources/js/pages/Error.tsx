import { usePage } from '@inertiajs/react';
import Identity from '../layouts/Identity';

interface Props {
    error: { status: number; message: string };
}

const messages: Record<number, [string, string]> = {
    401: ['Sesi sudah berakhir. Silakan masuk lagi.', 'Your session expired. Sign in again.'],
    403: [
        'Akses ditolak. Periksa akun dan pilih kembali ruang kerja.',
        'Access denied. Check your account and select your workspace again.',
    ],
    404: ['Halaman tidak ditemukan.', 'Page not found.'],
    409: ['Sesi berubah. Silakan coba lagi.', 'Your session changed. Please try again.'],
    419: ['Formulir kedaluwarsa. Silakan coba lagi.', 'Form expired. Please try again.'],
    429: ['Terlalu banyak percobaan. Tunggu sebelum mencoba lagi.', 'Too many attempts. Wait before trying again.'],
};

export default function Error({ error }: Props) {
    const { url } = usePage();
    if (/^\/(auth|workspace)\//.test(url)) {
        const copy = messages[error.status] ?? [
            'Permintaan gagal. Coba lagi nanti.',
            'Request failed. Try again later.',
        ];
        return (
            <Identity title={['Tidak dapat melanjutkan', 'Unable to continue']}>
                {(id) => (
                    <>
                        <p role="alert">{copy[id ? 0 : 1]}</p>
                        <a className="mt-5 block underline" href="/">
                            {id ? 'Kembali ke halaman masuk' : 'Back to sign-in'}
                        </a>
                    </>
                )}
            </Identity>
        );
    }
    return (
        <main className="flex min-h-screen items-center justify-center gap-4 bg-white p-6 text-slate-700">
            <span className="border-r border-slate-300 pr-4 font-medium">{error.status}</span>
            <p className="text-sm">{error.message}</p>
        </main>
    );
}
