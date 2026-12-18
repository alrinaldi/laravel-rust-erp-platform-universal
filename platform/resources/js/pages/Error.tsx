import Identity from '../layouts/Identity';
import { errorKey } from '../lib/errors';

export default function ErrorPage({ error }: { error: { status: number } }) {
    return (
        <Identity title="errorTitle">
            {(t) => (
                <>
                    <p role="alert">
                        {error.status} · {t(errorKey(error.status))}
                    </p>
                    <a className="mt-5 block underline" href={error.status === 409 ? '/workspace/home' : '/'}>
                        {t(error.status === 409 ? 'reload' : 'back')}
                    </a>
                </>
            )}
        </Identity>
    );
}
