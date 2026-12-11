'use strict';
// Names and chat that are slurs or obscenities, as Perfect Dark's lobby
// (pdlobbyd) refuses them. A letter also matches what stands in for it and
// may repeat. SEVERE: anywhere, spaces and dots left out; PART: inside one
// word; WHOLE: only a whole word (or with an s on). ALLOWED: ordinary words
// that hold one of them.
const LOOKS = {'a': 'a4@', 'b': 'b8', 'e': 'e3', 'g': 'g96q', 'i': 'i1l!|', 'l': 'l1i|', 'o': 'o0', 's': 's5$', 't': 't7+', 'u': 'uv', 'z': 'z2'};
const SEVERE = [
  'nigger', 'nigga', 'nigguh', 'niggah', 'niggur', 'faggot', 'fagot', 'fuck', 'phuck', 'cunt', 'kkk', '1488',
  'hitler', 'siegheil', 'whitepower', 'wetback', 'raghead', 'towelhead', 'cameljockey', 'porchmonkey',
  'junglebunny', 'jigaboo', 'zipperhead', 'spearchucker', 'chingchong', 'golliwog', 'pedophile',
  'paedophile',
];
const PART = [
  'niglet', 'nignog', 'negroid', 'beaner', 'tranny', 'shemale', 'retard', 'mongoloid', 'whore', 'slut',
  'bitch', 'asshole', 'pussy', 'penis', 'vagina', 'dildo', 'jizz', 'cumshot', 'cumslut', 'blowjob',
  'handjob', 'porn', 'wanker', 'shitty', 'shithead', 'bullshit', 'molest', 'rapist',
];
const WHOLE = [
  'nig', 'spic', 'spick', 'coon', 'kike', 'chink', 'gook', 'jap', 'paki', 'wog', 'wop', 'dago', 'honky',
  'injun', 'squaw', 'redskin', 'negro', 'hymie', 'fag', 'dyke', 'homo', 'lesbo', 'spaz', 'tard', 'nazi',
  'heil', 'rape', 'pedo', 'kys', 'anal', 'anus', 'cum', 'tits', 'twat', 'cock', 'wank', 'shit',
];
const ALLOWED = [
  'scunthorpe', 'snigger', 'niggard', 'shiitake', 'shitake', 'pussycat', 'pussywillow', 'retardant',
  'penistone', 'beanery', 'therapist', 'fagotto', 'lesbos',
];

const pattern = (w) => [...w].map((ch) => `[${LOOKS[ch] ?? ch}]+`).join('');
const any = (l) => l.map(pattern).join('|');
const severe = new RegExp(any(SEVERE));
const part = new RegExp(any(PART));
const wholeWord = new RegExp(`^[0-9]*(?:${any(WHOLE)})[s5$z]?[0-9]*$`);

function words(text) {
  const out = [];
  let letters = '';
  const flush = () => { if (letters.length > 1) out.push(letters); letters = ''; };
  for (const raw of String(text).replace(/([a-z])(?=[A-Z])/g, '$1 ').split(/[\s_.\-]+/)) {
    const w = raw.toLowerCase().replace(/[^a-z0-9@$!|+]/g, '');
    if (w.length === 1) { letters += w; continue; }
    flush();
    if (w) out.push(w);
  }
  flush();
  return out.map((w) => ALLOWED.reduce((x, ok) => x.replaceAll(ok, ''), w)).filter(Boolean);
}
function offends(name) {
  const w = words(name);
  return severe.test(w.join('')) || w.some((x) => part.test(x) || wholeWord.test(x));
}
// A chat line with such words starred out (all of it, if it takes several).
function mask(text) {
  const stars = (s) => s.replace(/[A-Za-z0-9@$!|+]/g, '*');
  const out = text.replace(/\S+/g, (w) => (offends(w) ? stars(w) : w));
  return offends(out) ? stars(out) : out;
}
module.exports = { offends, mask };
