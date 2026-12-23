import { en, type Dict } from './en';
import { fa } from './fa';

export function getDict(lang: 'en' | 'fa'): Dict {
  return lang === 'fa' ? fa : en;
}
