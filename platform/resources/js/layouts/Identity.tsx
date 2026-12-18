import { Head } from '@inertiajs/react';
import { useEffect, useState, type ReactNode } from 'react';

type Props = {
    title: [string, string];
    children: (indonesian: boolean) => ReactNode;
};

export default function Identity({ title, children }: Props) {
    const [id, setId] = useState(true);
    useEffect(() => {
        setId(sessionStorage.getItem('locale') !== 'en');
    }, []);
    const heading = title[id ? 0 : 1];
    return (
        <main
            lang={id ? 'id' : 'en'}
            className="identity min-h-dvh bg-ice text-navy selection:bg-blue-200 selection:text-navy"
        >
            <Head title={heading} />
            <header className="flex items-center justify-between bg-navy px-6 py-5 text-white sm:px-12">
                <span className="flex items-center gap-3 text-lg font-bold tracking-tight">
                    <svg width="32" height="32" viewBox="0 0 32 32" fill="none" strokeWidth="5" aria-hidden="true">
                        <path stroke="currentColor" d="M4 3v14a12 12 0 0 0 24 0V3" />
                        <path className="stroke-blue-300" d="M12 3v14a4 4 0 0 0 8 0V3" />
                    </svg>
                    Universal ERP
                </span>
                <button
                    type="button"
                    className="py-2 text-sm text-blue-100 underline underline-offset-4 hover:text-white focus-visible:outline-blue-300"
                    lang={id ? 'en' : 'id'}
                    onClick={() => {
                        sessionStorage.setItem('locale', id ? 'en' : 'id');
                        setId(!id);
                    }}
                >
                    {id ? 'English' : 'Bahasa Indonesia'}
                </button>
            </header>
            <section className="mx-auto max-w-md px-6 py-[12vh]">
                <h1 className="mb-8 text-4xl font-semibold tracking-tight">{heading}</h1>
                {children(id)}
            </section>
        </main>
    );
}
