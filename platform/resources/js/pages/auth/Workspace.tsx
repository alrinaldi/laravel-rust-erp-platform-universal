import { Form } from '@inertiajs/react';
import Identity from '../../layouts/Identity';

const labels = {
    business_unit: ['Unit bisnis', 'Business unit'],
    site: ['Lokasi', 'Site'],
    department: ['Departemen', 'Department'],
    warehouse: ['Gudang', 'Warehouse'],
};

type Props = {
    name: string;
    selector: string;
    companies: { id: string; code: string; name: string; timezone: string; currency: string }[];
    current: string | null;
    units: { code: string; name: string; kind: keyof typeof labels; depth: number; lock_version: number }[];
};

export default function Workspace({ name, selector, companies, current, units }: Props) {
    const active = companies.find((c) => c.id === current);
    return (
        <Identity title={[name, name]}>
            {(id) => (
                <>
                    {!companies.length ? (
                        <p>
                            {id
                                ? 'Hubungi admin untuk meminta akses perusahaan.'
                                : 'Contact your administrator to request company access.'}
                        </p>
                    ) : (
                        <Form method="post" action="/workspace/company" key={current}>
                            {({ processing, errors }) => (
                                <>
                                    <label htmlFor="company" className="block text-sm font-semibold">
                                        {id ? 'Perusahaan' : 'Company'}
                                    </label>
                                    <div className="mt-2 flex gap-2">
                                        <select
                                            id="company"
                                            name="company"
                                            defaultValue={current ?? ''}
                                            required
                                            className="min-w-0 flex-1 rounded-md border border-blue-line bg-white p-3"
                                        >
                                            <option value="" disabled>
                                                {id ? 'Pilih perusahaan' : 'Choose a company'}
                                            </option>
                                            {companies.map((c) => (
                                                <option key={c.id} value={c.id}>
                                                    {c.code} · {c.name}
                                                </option>
                                            ))}
                                        </select>
                                        <button
                                            disabled={processing}
                                            className="rounded-md bg-cobalt px-4 font-semibold text-white hover:bg-cobalt-dark"
                                        >
                                            {processing ? '…' : id ? 'Buka' : 'Open'}
                                        </button>
                                    </div>
                                    {errors.company && <p role="alert">{errors.company}</p>}
                                </>
                            )}
                        </Form>
                    )}
                    {active && (
                        <section className="mt-8" aria-live="polite">
                            <h2 className="text-xl font-semibold wrap-anywhere">{active.name}</h2>
                            <p className="mb-5 text-sm text-blue-900">
                                {active.currency} · {active.timezone}
                            </p>
                            <h3 className="mb-2 font-semibold">
                                {id ? 'Struktur organisasi' : 'Organization structure'}
                            </h3>
                            {!units.length && (
                                <p>{id ? 'Belum ada unit organisasi.' : 'No organizational units yet.'}</p>
                            )}
                            <ul className="divide-y divide-blue-100 border-y border-blue-200">
                                {units.map((unit) => (
                                    <li
                                        key={unit.code}
                                        className="py-3 wrap-anywhere"
                                        style={{ paddingInlineStart: Math.min(unit.depth, 6) * 16 }}
                                    >
                                        <span className="sr-only">
                                            {id ? 'Tingkat' : 'Level'} {unit.depth + 1},{' '}
                                        </span>
                                        {unit.depth > 0 && (
                                            <span aria-hidden="true" className="mr-2 text-cobalt">
                                                └
                                            </span>
                                        )}
                                        <span className="font-semibold">{unit.name}</span>
                                        <span className="ml-2 text-sm text-blue-900">
                                            {labels[unit.kind][id ? 0 : 1]} · {unit.code} · v{unit.lock_version}
                                        </span>
                                    </li>
                                ))}
                            </ul>
                        </section>
                    )}
                    <a href={selector} className="mt-6 block underline">
                        {id ? 'Ganti ruang kerja' : 'Switch workspace'}
                    </a>
                    <Form action="/workspace/logout" method="post">
                        {({ processing }) => (
                            <button disabled={processing} className="mt-5 py-2 underline">
                                {id ? 'Tutup ruang kerja' : 'Close workspace'}
                            </button>
                        )}
                    </Form>
                </>
            )}
        </Identity>
    );
}
