import type { Key } from './i18n';
const errors: Partial<Record<number, Key>> = {
    401: 'expired',
    403: 'forbidden',
    404: 'notFound',
    409: 'conflict',
    419: 'expired',
    422: 'invalid',
    429: 'limited',
};
export const errorKey = (status: number): Key => errors[status] ?? 'failed';
