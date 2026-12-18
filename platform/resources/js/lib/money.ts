import type { Locale } from './i18n';
function format(value: string, locale: Locale, options: Intl.NumberFormatOptions) {
    if (!/^-?\d+(?:\.\d+)?$/.test(value)) throw new TypeError('invalid_decimal');
    const formatter = new Intl.NumberFormat(locale === 'id' ? 'id-ID' : 'en-US', options);
    // ECMA-402 accepts decimal strings directly. Some TypeScript libs still narrow this to numeric inputs.
    return (formatter.format as unknown as (exact: string) => string)(value);
}
export const formatMoney = (amount: string, currency: string, locale: Locale, minorUnits?: number) =>
    format(amount, locale, {
        style: 'currency',
        currency,
        minimumFractionDigits: minorUnits,
        maximumFractionDigits: minorUnits,
    });
export const formatQuantity = (quantity: string, locale: Locale) =>
    format(quantity, locale, { maximumFractionDigits: 100 });
