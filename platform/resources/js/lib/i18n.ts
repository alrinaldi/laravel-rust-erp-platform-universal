import { useState, useEffect } from 'react';
import { auth } from './auth';

const catalogue = {
    ...auth,
    account: ['Akun saya', 'My account'],
    settings: ['Pengaturan', 'Settings'],
    archivist: ['Pengelola dokumen', 'Document manager'],
    configurator: ['Pengelola pengaturan', 'Settings administrator'],
    language: ['Bahasa perusahaan', 'Company language'],
    inherit: ['Ikuti tenant', 'Use tenant language'],
    businessDate: ['Tanggal bisnis', 'Business date'],
    currentPolicy: ['Aturan mata uang tersimpan', 'Saved currency policy'],
    minorUnits: ['Digit desimal', 'Decimal places'],
    rounding: ['Pembulatan', 'Rounding'],
    example: ['Contoh', 'Example'],
    unknownCurrency: ['Pilih mata uang yang didukung.', 'Select a supported currency.'],
    half_up: ['Nilai tengah menjauhi nol', 'Ties away from zero'],
    half_even: ['Nilai tengah ke angka genap', 'Ties to even'],
    half_down: ['Nilai tengah mendekati nol', 'Ties toward zero'],
    up: ['Menjauhi nol', 'Away from zero'],
    down: ['Mendekati nol', 'Toward zero'],
    ceiling: ['Ke atas', 'Toward positive infinity'],
    floor: ['Ke bawah', 'Toward negative infinity'],
    overview: ['Ringkasan', 'Overview'],
    organization: ['Organisasi', 'Organization'],
    access: ['Kelola akses', 'Manage access'],
    workspace: ['Ruang kerja', 'Workspace'],
    company: ['Perusahaan', 'Company'],
    activeCompany: ['Perusahaan aktif', 'Active company'],
    switchCompany: ['Ganti perusahaan', 'Switch company'],
    chooseCompany: ['Pilih perusahaan', 'Choose a company'],
    noAccess: [
        'Hubungi admin untuk meminta akses perusahaan.',
        'Contact your administrator to request company access.',
    ],
    chooseHint: [
        'Pilih perusahaan untuk melihat unit organisasi yang dapat Anda akses.',
        'Choose a company to see your available organizational units.',
    ],
    switchWorkspace: ['Ganti ruang kerja', 'Switch workspace'],
    closeWorkspace: ['Tutup ruang kerja', 'Close workspace'],
    units: ['Unit organisasi', 'Organizational units'],
    unit: ['Nama unit', 'Unit name'],
    kind: ['Jenis', 'Type'],
    code: ['Kode', 'Code'],
    version: ['Versi', 'Version'],
    business_unit: ['Unit bisnis', 'Business unit'],
    site: ['Lokasi', 'Site'],
    department: ['Departemen', 'Department'],
    warehouse: ['Gudang', 'Warehouse'],
    reader: ['Pembaca', 'Reader'],
    delegator: ['Pemberi akses', 'Delegator'],
    manager: ['Pengelola', 'Manager'],
    allCompany: ['Seluruh perusahaan', 'Entire company'],
    member: ['Email anggota', 'Member email'],
    scope: ['Cakupan', 'Scope'],
    role: ['Peran', 'Role'],
    action: ['Tindakan', 'Action'],
    user: ['Pengguna', 'User'],
    chooseAction: ['Pilih tindakan', 'Select action'],
    grant: ['Berikan peran', 'Grant role'],
    revoke: ['Cabut peran', 'Revoke role'],
    save: ['Simpan perubahan', 'Save changes'],
    saved: ['Perubahan tersimpan.', 'Changes saved.'],
    accessError: ['Periksa email anggota dan data akses.', 'Check the member email and access details.'],
    assignments: ['Daftar peran', 'Role assignments'],
    changeRole: ['Ubah peran anggota', 'Change member role'],
    confirmRevoke: ['Cabut peran yang dipilih?', 'Revoke the selected role?'],
    emptyUnits: ['Belum ada unit organisasi.', 'No organizational units yet.'],
    emptyResults: ['Tidak ada unit yang cocok.', 'No matching units.'],
    search: ['Cari nama atau kode', 'Search by name or code'],
    submitSearch: ['Cari', 'Search'],
    reset: ['Atur ulang', 'Reset'],
    sort: ['Urutkan', 'Sort'],
    tree: ['Hierarki', 'Hierarchy'],
    level: ['Tingkat', 'Level'],
    next: ['Berikutnya', 'Next'],
    previous: ['Sebelumnya', 'Previous'],
    pageNumber: ['Halaman {page} dari {pages}', 'Page {page} of {pages}'],
    allUnits: ['Lihat semua', 'View all'],
    menu: ['Menu utama', 'Main menu'],
    close: ['Tutup', 'Close'],
    cancel: ['Batal', 'Cancel'],
    loading: ['Memuat…', 'Loading…'],
    details: ['Detail unit', 'Unit details'],
    skip: ['Lewati ke konten', 'Skip to content'],
    currency: ['Mata uang', 'Currency'],
    timezone: ['Zona waktu', 'Time zone'],
    chooseError: ['Pilih perusahaan yang tersedia.', 'Select an available company.'],
    errorTitle: ['Tidak dapat melanjutkan', 'Unable to continue'],
    expired: ['Sesi berakhir. Silakan masuk lagi.', 'Your session expired. Sign in again.'],
    forbidden: ['Anda tidak memiliki akses ke halaman ini.', 'You do not have access to this page.'],
    notFound: ['Halaman tidak ditemukan.', 'Page not found.'],
    conflict: ['Data berubah. Muat ulang sebelum mencoba lagi.', 'This record changed. Reload before trying again.'],
    invalid: ['Periksa data yang Anda masukkan.', 'Check the information you entered.'],
    limited: ['Terlalu banyak percobaan. Tunggu sebelum mencoba lagi.', 'Too many attempts. Wait before trying again.'],
    failed: ['Permintaan gagal. Coba lagi nanti.', 'Request failed. Try again later.'],
    back: ['Kembali ke halaman masuk', 'Back to sign-in'],
    reload: ['Muat ulang', 'Reload'],
    empty: ['Belum ada data.', 'No records yet.'],
} as const;
export type Key = keyof typeof catalogue;
export type Locale = 'id' | 'en';
export function translate(locale: Locale) {
    return (key: Key, params: Record<string, string | number> = {}) =>
        catalogue[key][locale === 'id' ? 0 : 1].replace(/\{(\w+)\}/g, (match: string, name: string) =>
            Object.hasOwn(params, name) ? String(params[name]) : match,
        );
}
export type Translator = ReturnType<typeof translate>;
export function useLocale(fallback: Locale = 'id') {
    const [preferred, setPreferred] = useState<Locale | null>(() => {
        const stored = typeof window === 'undefined' ? null : sessionStorage.getItem('locale');
        return stored === 'id' || stored === 'en' ? stored : null;
    });
    const locale = preferred ?? fallback;
    useEffect(() => {
        document.documentElement.lang = locale;
    }, [locale]);
    return {
        locale,
        t: translate(locale),
        toggle: () => {
            const next = locale === 'id' ? 'en' : 'id';
            sessionStorage.setItem('locale', next);
            setPreferred(next);
        },
    };
}
export function formatBusinessDate(date: string, locale: Locale) {
    return new Intl.DateTimeFormat(locale === 'id' ? 'id-ID' : 'en-US', {
        dateStyle: 'medium',
        timeZone: 'UTC',
    }).format(new Date(date + 'T00:00:00Z'));
}
