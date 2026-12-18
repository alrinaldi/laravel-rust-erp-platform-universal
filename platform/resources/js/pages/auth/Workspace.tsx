import { Form } from '@inertiajs/react';
import { useState } from 'react';
import Identity from '../../layouts/Identity';

const labels = {
    business_unit: ['Unit bisnis', 'Business unit'],
    site: ['Lokasi', 'Site'],
    department: ['Departemen', 'Department'],
    warehouse: ['Gudang', 'Warehouse'],
};

const roles = {
    reader: ['Pembaca', 'Reader'],
    delegator: ['Pemberi akses', 'Delegator'],
    manager: ['Pengelola', 'Manager'],
};

type Role = keyof typeof roles;
type Props = {
    delegation: { site: string | null; roles: Role[] }[];
    assignments: { site: string | null; user: string; role: Role }[] | null;
    name: string;
    selector: string;
    companies: { id: string; code: string; name: string; timezone: string; currency: string }[];
    current: string | null;
    units: { code: string; name: string; kind: keyof typeof labels; depth: number; lock_version: number }[];
};

export default function Workspace({ name, selector, companies, current, units, delegation, assignments }: Props) {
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
                            {delegation.length > 0 && (
                                <Access
                                    key={active.id}
                                    company={active.id}
                                    id={id}
                                    delegation={delegation}
                                    assignments={assignments}
                                />
                            )}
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

function Access({
    company,
    id,
    delegation,
    assignments,
}: Pick<Props, 'delegation' | 'assignments'> & { company: string; id: boolean }) {
    const [site, setSite] = useState(delegation[0].site ?? '');
    const selected = delegation.find((item) => (item.site ?? '') === site) ?? delegation[0];
    const full = id ? 'Seluruh perusahaan' : 'Entire company';
    const field = 'mt-1 block w-full rounded-md border border-blue-line bg-white px-3 py-2';
    return (
        <details className="mt-6 border-y border-blue-200 py-3">
            <summary className="cursor-pointer font-semibold text-cobalt-dark">
                {id ? 'Kelola akses' : 'Manage access'}
            </summary>
            {assignments && (
                <ul className="my-3 divide-y divide-blue-100 text-sm">
                    {assignments.map((row) => (
                        <li key={JSON.stringify(row)} className="flex justify-between gap-3 py-2 wrap-anywhere">
                            <span>
                                {id ? 'Pengguna' : 'User'} #{row.user}
                            </span>
                            <span>
                                {roles[row.role][id ? 0 : 1]} · {row.site ?? full}
                            </span>
                        </li>
                    ))}
                </ul>
            )}
            <Form action="/workspace/roles" method="post" className="mt-4 grid gap-4" resetOnSuccess={['email']}>
                {({ processing, errors, recentlySuccessful }) => (
                    <>
                        <input type="hidden" name="company" value={company} />
                        <label>
                            {id ? 'Email anggota' : 'Member email'}
                            <input
                                className={field}
                                name="email"
                                type="email"
                                autoComplete="off"
                                maxLength={254}
                                required
                            />
                        </label>
                        <label>
                            {id ? 'Cakupan' : 'Scope'}
                            <select
                                className={field}
                                name="site"
                                value={selected.site ?? ''}
                                onChange={(event) => setSite(event.target.value)}
                            >
                                {delegation.map((item) => (
                                    <option key={item.site ?? ''} value={item.site ?? ''}>
                                        {item.site ?? full}
                                    </option>
                                ))}
                            </select>
                        </label>
                        <label>
                            {id ? 'Peran' : 'Role'}
                            <select key={selected.site ?? ''} className={field} name="role">
                                {selected.roles.map((role) => (
                                    <option key={role} value={role}>
                                        {roles[role][id ? 0 : 1]}
                                    </option>
                                ))}
                            </select>
                        </label>
                        <label>
                            {id ? 'Tindakan' : 'Action'}
                            <select className={field} name="action" required defaultValue="">
                                <option value="" disabled>
                                    {id ? 'Pilih tindakan' : 'Select action'}
                                </option>
                                <option value="grant">{id ? 'Berikan peran' : 'Grant role'}</option>
                                <option value="revoke">{id ? 'Cabut peran' : 'Revoke role'}</option>
                            </select>
                        </label>
                        {Object.keys(errors).length > 0 && (
                            <p role="alert">{id ? 'Periksa data akses.' : 'Check the access details.'}</p>
                        )}
                        <button
                            disabled={processing}
                            className="rounded-md bg-cobalt p-3 font-semibold text-white hover:bg-cobalt-dark"
                        >
                            {processing ? '…' : id ? 'Simpan perubahan' : 'Save changes'}
                        </button>
                        {recentlySuccessful && <p role="status">{id ? 'Perubahan tersimpan.' : 'Changes saved.'}</p>}
                    </>
                )}
            </Form>
        </details>
    );
}
