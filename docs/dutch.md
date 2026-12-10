# Dutch

Speak and Sing read Dutch once you choose it: **NL**, next to "Text is IPA" in Speak and next to
the lyrics in Sing. It is one setting for both tabs, kept on the device with Sing's words. Dutch
is written in Latin letters, so the lyrics router can't tell it from English by script
([language-front-ends.md](language-front-ends.md)); English stays the default. Hangul, Cyrillic
and Han characters in the same lyrics still go to their own front ends, and so does pinyin
written with a tone digit, a macron or a caron (`ni3`, `nǐ`, `mā`): a word with only an acute or
a grave is Dutch here (`hé`, `hè`, `én`).

`crates/chimera/src/phonetics/dutch.rs` reads the spelling by rule, with a short list of respelled
words and no dictionary, onto the existing inventory (no new sounds; two new diphthong names, `ɛi`
and `ɑu`, made of vowels the inventory has).

**No Dutch speaker has listened to it yet.** The rules below were checked as text (what
`chimera syllables "…" nl` prints) and by tests, not by ear.

## Writing it

- Type it as you'd write it, with ë ï ü where a syllable starts (`België`, `reünie`) and é è
  where you'd write them (`café`, `hè`, `één`). An accent typed or pasted as its own character
  (e + ◌̈) reads the same.
- **An acute says where the stress is**, as in Dutch writing: `vóórkomen` and `voorkómen`,
  `dát`, `één`.
- `'t`, `'k`, `'m`, `m'n`, `z'n`, `zo'n` and `auto's` are read as written.
- In Sing, a vowel is a note: words split where Dutch spelling splits them (`zit-ten`,
  `la-chen`, `ge-ge-ven`). `-` alone holds the previous vowel onto the next note.
- **Hyphenate a compound the rules misread**: each part is read as a word, so `op-eten` is
  [ɔp etən] where `opeten` is read o-pe-ten, and `zonne-schijn` keeps its schwa. A first part
  before be-, ge-, ver- is found without one (`afgebeld`, `onbekend`, `voorgesteld`).
- Numbers are read out in Speak (`23` → "drie en twintig", `1.250,5` → "duizend twee honderd
  vijftig komma vijf").

## What it does

| | |
|---|---|
| Vowel length | a single vowel letter is long in an open syllable, short in a closed one: maken [makən], makken [mɑkən], maak [mak]. ch, ng, x and a doubled consonant close the syllable before them (lachen [lɑxən]); a stop and a liquid start one together (ze-bra), an s stays behind (kos-ten) |
| Vowels | a [ɑ a], e [ɛ e], i [ɪ i], o [ɔ o], u [œ y]; ie [i], oe [u], eu [ø], uu [y]; ij ei [ɛi], ui [œy], ou au [ɑu]. Short u is the inventory's [œ]: Dutch [ʏ] is not in it |
| Glides | aai ooi oei end in [j] (mooi [moj]); ieuw eeuw uw end in [w] (nieuw [niw]) and open the next syllable as [ʋ] (nieuwe); the w of ouw is silent unless a vowel follows |
| Schwa | a final -e -en -el -er -em -es -end -erd -eld -ert -elt; a medial open e (kinderen, telefoon) or one closed by r, l or n (wandelde, anderhalf), but not in the syllable before a last schwa syllable that starts with another consonant, where the stem's vowel is (opgeven [ɔpxevən], meenemen, opmerken, momenten); -ig [əx], -lijk [lək] |
| Prefixes | be-, ge-, ver- are schwa syllables, her- and ont- keep their vowel, and the rest is read as a word: gegeven [ɣəɣevən], vergeten [vəɾɣetən], verteld [vəɾtɛlt]. Not where the rest would be one schwa syllable: geven, beter, verder, bezig |
| Consonants | g [ɣ], ch [x], sch [sx] (-isch [is]), w [ʋ], r a tap [ɾ], ng [ŋ], nk [ŋk], sj [ʃ], -tie [tsi], -tion [ʃɔn]; a last h is silent (joh); b d g v z devoice at the end of a syllable (hand [hɑnt]); p t k unaspirated, as Finnish's are |
| Stress | where an acute is; else the first full vowel after any prefix, unless the word ends in a suffix that takes it (-iek -uur -ier -aal -eel -eur -ief -ist -teit -oen -ant -ent -tion -theek) or puts it just before (-tie, -isch, -enten). Speak only: a sung note has no stress |
| Intonation | a question mark asks; everything else is a statement |

## Not yet

- **A native speaker's ear**, and scramble-test material.
- **Stress and schwa are rules of thumb.** Loans and words with final stress outside the suffix
  list get initial stress (`adres`, `probleem`), and with it a wrong schwa now and then
  (`generaal` is read ge-ne-raal with a prefix). Spelling doesn't tell a verb from a noun: `regent`
  and `tekent` are read like `student`, and `proberen` needed a respelling where `kinderen`
  doesn't. The respelling list in `dutch.rs` (`RESPELLED`) is the place to fix a word.
- **The plugin** reads Latin script as English, like every language chosen with a chip: Dutch
  is in the web app only.
- **Compounds** are read as one word unless hyphenated (above): `zonneschijn` and `pannenkoek`
  get a full e where the parts meet, `opbelt` a schwa.
- **Short u** is [œ], more open than Dutch [ʏ].
- **One accent, leaning south**: a voiced [ɣ] for g, a tapped r, plain [e o ø] and a kept final
  -n are closer to Belgian Dutch than to the Randstad's [x χ], uvular r and glided vowels; w is
  [ʋ] and -tie [tsi], as in the north. There is no switch between them.
- **No assimilation across words**, no dropped final n ("lopen" keeps its [n]).
- French and English loans are read as Dutch (`route`, `team`), apart from a few respelled ones.
