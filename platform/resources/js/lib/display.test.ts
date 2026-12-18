import { expect, it } from 'vitest';
import { formatMoney, formatQuantity } from './money';
import { formatBusinessDate, translate } from './i18n';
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
it('keeps server business dates and currency scale in local display', () => {
    expect(formatBusinessDate('2026-08-01', 'id')).toBe('1 Agu 2026');
    expect(formatBusinessDate('2026-08-01', 'en')).toBe('Aug 1, 2026');
    expect(formatMoney('12', 'USD', 'en', 3)).toBe('$12.000');
});
