// SPDX-License-Identifier: AGPL-3.0-or-later
// Round-2 spike (S9): tenant-scoped list + form with a decimal amount kept as a string end to end.
import { useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

interface Invoice {
    number: string;
    amount: string; // exact decimal as text; never parsed into a JS number
    currency: string;
}

interface Props {
    tenant: string;
    invoices: Invoice[];
}

export default function Invoices({ tenant, invoices }: Props) {
    const form = useForm({ number: '', amount: '' });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post('/spike/invoices', { onSuccess: () => form.reset() });
    }

    return (
        <main className="mx-auto max-w-2xl p-6">
            <h1 className="text-xl font-semibold">Invoices — tenant {tenant}</h1>
            <table className="mt-4 w-full text-left">
                <thead>
                    <tr>
                        <th scope="col">Number</th>
                        <th scope="col" className="text-right">Amount</th>
                    </tr>
                </thead>
                <tbody>
                    {invoices.length === 0 && (
                        <tr>
                            <td colSpan={2}>No invoices yet.</td>
                        </tr>
                    )}
                    {invoices.map((invoice) => (
                        <tr key={invoice.number}>
                            <td>{invoice.number}</td>
                            <td className="text-right tabular-nums">
                                {invoice.currency} {invoice.amount}
                            </td>
                        </tr>
                    ))}
                </tbody>
            </table>
            <form onSubmit={submit} className="mt-6 grid gap-3" noValidate>
                <label>
                    Number
                    <input name="number" value={form.data.number} onChange={(e) => form.setData('number', e.target.value)} aria-invalid={!!form.errors.number} />
                </label>
                {form.errors.number && <p role="alert">{form.errors.number}</p>}
                <label>
                    Amount
                    <input name="amount" inputMode="decimal" value={form.data.amount} onChange={(e) => form.setData('amount', e.target.value)} aria-invalid={!!form.errors.amount} />
                </label>
                {form.errors.amount && <p role="alert">{form.errors.amount}</p>}
                <button type="submit" disabled={form.processing}>Save</button>
            </form>
        </main>
    );
}
