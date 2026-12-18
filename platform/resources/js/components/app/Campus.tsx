// Original axonometric illustration. Repeated facade details keep the drawing crisp at any scale.
export function Campus() {
    return (
        <svg
            aria-hidden="true"
            className="pointer-events-none absolute right-0 bottom-0 -z-10 hidden h-full w-[52%] md:block"
            viewBox="0 0 480 200"
            preserveAspectRatio="xMaxYMax slice"
            fill="none"
            stroke="#4881d4"
            strokeWidth="1.1"
            strokeLinejoin="round"
        >
            <defs>
                <pattern id="grid" width="56" height="28" patternUnits="userSpaceOnUse">
                    <path d="M0 0 56 28M56 0 0 28" stroke="#b2cef5" strokeWidth=".7" />
                </pattern>
                <g id="tree">
                    <path d="M0 0v-14" />
                    <path d="M0-6C-13-6-7-30 0-32 7-30 13-6 0-6Z" fill="#bbd9ff" />
                    <path d="M0-2v-20M0-12l4-5" />
                </g>
                <g id="floor">
                    <path d="M2 0v6l72 36v-6z" fill="#699deb" />
                    <path d="M80 36v6l51-25.5v-6z" fill="#cde2ff" />
                    {Array.from({ length: 8 }, (_, i) => (
                        <path key={i} d={`M${8 + i * 9} ${3 + i * 4.5}v6`} stroke="#e6f2ff" />
                    ))}
                </g>
            </defs>
            <path fill="url(#grid)" stroke="none" d="M0 0h480v200H0z" />
            <path fill="#afd0ff" stroke="none" d="m65 171 211-101 204 95v35H124z" />
            <path fill="#e8f3ff" d="m48 164 239-119 216 108-226 114z" />
            <path d="M20 195 294 58m53 166 159-79M5 202l198-99m164 123 140-70" stroke="#80abeb" />
            <g transform="translate(184 42)">
                <path d="M0 0 55-27.5 132 11 77 38.5z" fill="#f5faff" />
                <path d="M0 0v103l77 38.5v-103z" fill="#d5e8ff" />
                <path d="M77 38.5 132 11v103l-55 27.5z" fill="#f3f8ff" />
                {Array.from({ length: 7 }, (_, i) => (
                    <use href="#floor" key={i} y={6 + i * 13} />
                ))}
                <path d="M8 0 55-23.5 124 11 77 34.5zM55-23.5v5L13 2.5" />
                <path d="M44-7 63-16 87-4 68 5z" fill="white" />
                <path d="M44-7v9l24 12V5z" fill="#b9d7ff" />
                <path d="M68 5v9l19-9v-9z" fill="#e6f1ff" />
                <path d="M77 38.5v103" stroke="#215bb6" strokeWidth="2" />
            </g>
            <g transform="translate(307 106)">
                <path d="M0 0 55-27.5 155 22.5l-55 27.5Z" fill="#f8fbff" />
                <path d="M0 0v49l100 50V50Z" fill="#c6e0ff" />
                <path d="M100 50 155 22.5v49L100 99Z" fill="#eef6ff" />
                {[0, 1, 2, 3].map((i) => (
                    <g key={i} transform={`translate(${i * 23} ${i * 11.5})`}>
                        <path d="M7 48V20l17 8.5v28Z" fill="#669ce6" />
                        <path d="M7 14l17 8.5M7 28l17 8.5M7 34l17 8.5M7 40l17 8.5" stroke="#f0f6ff" />
                        <path d="m11 0 43-21.5" />
                    </g>
                ))}
                <path d="m106 57 42-21v10l-42 21z" fill="#aacfff" />
            </g>
            <path d="M81 155 134 129 203 163 150 190Z" fill="#bdd8ff" />
            {[98, 118, 138, 158].map((x, i) => (
                <use key={x} href="#tree" x={x} y={151 - i * 10} />
            ))}
            <use href="#tree" x="171" y="167" />
            <use href="#tree" x="194" y="178" />
            <use href="#tree" x="219" y="190" />
            <path stroke="#78a6e4" d="M86 93V52l52-26M383 78V35l42-21m-85 43 20-10V16" strokeDasharray="3 4" />
            {[
                [138, 26],
                [425, 14],
                [360, 16],
            ].map(([x, y]) => (
                <circle key={x} cx={x} cy={y} r="4" fill="#f6faff" />
            ))}
        </svg>
    );
}
