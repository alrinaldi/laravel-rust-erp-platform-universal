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
            className="min-h-dvh bg-[#f4f7fa] text-[#132e45] selection:bg-teal-200 [&_button]:cursor-pointer [&_button:disabled]:cursor-wait [&_button:disabled]:opacity-60 [&_:focus-visible]:outline-3 [&_:focus-visible]:outline-offset-4 [&_:focus-visible]:outline-blue-600"
        >
            <Head title={heading} />
            <header className="flex items-center justify-between border-b border-slate-300 px-6 py-5 sm:px-12">
                <span className="flex items-center gap-3 text-lg font-bold tracking-tight">
                    <svg width="32" height="32" viewBox="0 0 32 32" fill="none" strokeWidth="5" aria-hidden="true">
                        <path stroke="currentColor" d="M4 3v14a12 12 0 0 0 24 0V3" />
                        <path stroke="#08786c" d="M12 3v14a4 4 0 0 0 8 0V3" />
                    </svg>
                    Universal ERP
                </span>
                <button
                    type="button"
                    className="py-2 text-sm underline underline-offset-4"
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
