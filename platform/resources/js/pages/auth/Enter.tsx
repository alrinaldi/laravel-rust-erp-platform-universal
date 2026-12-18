import { Form } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import Identity from '../../layouts/Identity';

export default function Enter({ name }: { name: string }) {
    const [ticket, setTicket] = useState('');
    useEffect(() => {
        const value = window.location.hash.slice(1);
        if (/^[a-f0-9]{64}$/.test(value)) setTicket(value);
        window.history.replaceState(window.history.state, '', window.location.pathname);
    }, []);
    return (
        <Identity title={['Buka ruang kerja', 'Open workspace']}>
            {(id) => (
                <>
                    <p className="mb-5 font-semibold wrap-anywhere">{name}</p>
                    {ticket ? (
                        <Form method="post" action="/workspace/enter" className="space-y-5">
                            {({ processing, hasErrors }) => (
                                <>
                                    <input type="hidden" name="password" value={ticket} />
                                    <label className="block">
                                        {id
                                            ? 'Konfirmasi email akun dalam 60 detik.'
                                            : 'Confirm your account email within 60 seconds.'}
                                        <input
                                            className="mt-2 block w-full rounded-md border border-blue-line bg-white p-3"
                                            name="email"
                                            type="email"
                                            required
                                            autoComplete="username"
                                            maxLength={254}
                                        />
                                    </label>
                                    {hasErrors && (
                                        <p role="alert">{id ? 'Periksa email akun.' : 'Check your account email.'}</p>
                                    )}
                                    <button
                                        disabled={processing}
                                        className="w-full rounded-md bg-cobalt py-3 font-semibold text-white hover:bg-cobalt-dark"
                                    >
                                        {id ? 'Lanjutkan' : 'Continue'}
                                    </button>
                                </>
                            )}
                        </Form>
                    ) : (
                        <p role="status">
                            {id ? 'Buka kembali dari pemilih ruang kerja.' : 'Reopen from the workspace selector.'}
                        </p>
                    )}
                </>
            )}
        </Identity>
    );
}
