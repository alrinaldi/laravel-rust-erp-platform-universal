import { expect, it } from 'vitest';
import { formatMoney, formatQuantity } from './money';
import { translate } from './i18n';
import { errorKey } from './errors';

it('preserves decimal strings beyond the safe integer range', () => {
    expect(formatMoney('9007199254740993.21', 'USD', 'en')).toBe('$9,007,199,254,740,993.21');
    expect(formatQuantity('9007199254740993.0000000000000001', 'id')).toBe('9.007.199.254.740.993,0000000000000001');
    expect(() => formatQuantity('1e10', 'id')).toThrow();
});
it('renders local labels, paging and safe error fallbacks', () => {
    expect(translate('id')('pageNumber', { page: 2, pages: 3 })).toBe('Halaman 2 dari 3');
    expect(translate('en')('site')).toBe('Site');
    expect(errorKey(409)).toBe('conflict');
    expect(errorKey(502)).toBe('failed');
});
