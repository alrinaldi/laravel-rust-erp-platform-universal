import { Form } from '@inertiajs/react';
import Identity from '../../layouts/Identity';

export default function Workspace({ name, selector }: { name: string; selector: string }) {
    return (
        <Identity title={[name, name]}>
            {(id) => (
                <>
                    <p>
                        {id
                            ? 'Anda terhubung ke ruang kerja ini. Hubungi admin untuk mendapatkan akses modul.'
                            : 'You are connected to this workspace. Contact your administrator for module access.'}
                    </p>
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
