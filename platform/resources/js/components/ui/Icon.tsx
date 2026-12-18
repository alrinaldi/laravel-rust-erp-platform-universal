const paths = {
    settings: 'M3 7h4m4 0h10M3 17h10m4 0h4M11 7a2 2 0 1 1-4 0 2 2 0 1 1 4 0M17 17a2 2 0 1 1-4 0 2 2 0 1 1 4 0',
    overview: 'M3 3h7v7H3z M14 3h7v7h-7z M3 14h7v7H3z M14 14h7v7h-7z',
    organization: 'M9 3h6v5H9z M3 16h6v5H3z M15 16h6v5h-6z M12 8v4 M6 16v-4h12v4',
    access: 'M12 2 3.5 5.5V11q0 7 8.5 11 8.5-4 8.5-11V5.5z M8.5 11.5l2.5 2.5 4.5-5',
    site: 'M20 10c0 5-8 12-8 12S4 15 4 10a8 8 0 1 1 16 0 M15 10a3 3 0 1 1-6 0 3 3 0 0 1 6 0',
    warehouse: 'M3 21V8l9-5 9 5v13z M7 21V11h10v10 M7 15h10 M7 18h10',
    department:
        'M14 8a4 4 0 1 1-8 0 4 4 0 0 1 8 0 M3 20v-1a6 5 0 0 1 6-5h2a6 5 0 0 1 6 5v1 M17 5a3 3 0 0 1 0 6 M18 14q4 1 4 6',
    business_unit: 'M2 21h20 M4 21V3h11v18 M15 9h5v12 M8 7h3 M8 11h3 M8 15h3',
    swap: 'M4 8h16l-4-4 M20 16H4l4 4',
    right: 'm9 6 6 6-6 6',
    down: 'm6 9 6 6 6-6',
    arrow: 'M3 12h17m-6-6 6 6-6 6',
    out: 'M10 4H4v16h6 M9 12h12l-5-5 M21 12l-5 5',
    globe: 'M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0 M2 12h20 M12 2q-9 10 0 20 9-10 0-20',
    clock: 'M22 12a10 10 0 1 1-20 0 10 10 0 0 1 20 0 M12 6v6l4 2',
    currency: 'M2 5h20v14H2z M15 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0 M5 12h.2 M19 12h.2',
    menu: 'M3 5h18M3 12h18M3 19h18',
    close: 'M5 5l14 14M19 5 5 19',
    check: 'm4 12 5 5L20 6',
    search: 'M18 10.5a7.5 7.5 0 1 1-15 0 7.5 7.5 0 0 1 15 0M16 16l5 5',
};
export type SymbolName = keyof typeof paths;
export function Icon({ name, size = 19 }: { name: SymbolName; size?: number }) {
    return (
        <svg
            aria-hidden="true"
            width={size}
            height={size}
            viewBox="0 0 24 24"
            className="shrink-0"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.7"
            strokeLinejoin="round"
            strokeLinecap="round"
        >
            <path d={paths[name]} />
        </svg>
    );
}
