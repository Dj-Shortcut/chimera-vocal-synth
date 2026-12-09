//! Dutch G2P: vowel length by syllable, schwa, prefixes, final devoicing, stress, numbers,
//! phrases, and the lyrics front end.
use chimera::anatomy::human::BodyMix;
use chimera::phonetics::dutch::{lyrics_to_syllables, to_phrases, word};
use chimera::phonetics::mandarin::MandarinLexicon;
use chimera::phonetics::planner::is_vowel;
use chimera::phonetics::sing::{SongOptions, SungNote, plan_song};
use chimera::phonetics::syllables::{Lang, lyrics_in};
use chimera::phonetics::{Intonation, Segment};

/// Segments as IPA, a stress mark before the stressed vowel and a space after each word.
fn shown(segs: &[Segment]) -> String {
    segs.iter().map(|s| format!("{}{}{}", if s.stress == Some(1) { "ˈ" } else { "" }, s.ipa, if s.word_end == Some(true) { " " } else { "" })).collect::<String>().trim_end().to_string()
}
fn nl(text: &str) -> String {
    to_phrases(text).iter().map(|p| shown(&p.segments)).collect::<Vec<_>>().join(" | ")
}
fn w(typed: &str) -> String {
    shown(&word(typed))
}
/// A lyric's syllables as their texts, joined by "-".
fn split(text: &str) -> String {
    lyrics_to_syllables(text).iter().map(|s| s.text.as_str()).collect::<Vec<_>>().join("-")
}

#[test]
fn a_single_vowel_is_long_in_an_open_syllable_and_short_in_a_closed_one() {
    assert_eq!(w("maken"), "mˈakən");
    assert_eq!(w("makken"), "mˈɑkən");
    assert_eq!(w("maak"), "mˈak");
    assert_eq!(w("boten"), "bˈotən");
    assert_eq!(w("botten"), "bˈɔtən");
    assert_eq!(w("muren"), "mˈyɾən");
    assert_eq!(w("dus"), "dˈœs");
    // ch, ng and x close the syllable before them
    assert_eq!(w("lachen"), "lˈɑxən");
    assert_eq!(w("zingen"), "zˈɪŋən");
    // a stop and a liquid start a syllable together; an s stays behind
    assert_eq!(w("zebra"), "zˈebɾa");
    assert_eq!(w("kosten"), "kˈɔstən");
}

#[test]
fn vowel_groups_and_glides() {
    assert_eq!(w("boek"), "bˈuk");
    assert_eq!(w("deur"), "dˈøɾ");
    assert_eq!(w("huis"), "hˈœys");
    assert_eq!(w("ijs"), "ˈɛis");
    assert_eq!(w("klein"), "klˈɛin");
    assert_eq!(w("koud"), "kˈɑut");
    // the w of ouw is silent unless a vowel follows; the u of ieuw and eeuw is only written
    assert_eq!(w("vrouw"), "vɾˈɑu");
    assert_eq!(w("vrouwen"), "vɾˈɑuʋən");
    assert_eq!(w("nieuw"), "nˈiw");
    assert_eq!(w("leeuwen"), "lˈeʋən");
    assert_eq!(w("mooi"), "mˈoj");
    assert_eq!(w("draaien"), "dɾˈajən");
    assert_eq!(w("duw"), "dˈyw");
    // a diaeresis starts a syllable, an acute keeps the vowel long
    assert_eq!(w("België"), "bˈɛlɣiə");
    assert_eq!(w("café"), "kafˈe");
    assert_eq!(w("IJsland"), "ˈɛislɑnt");
    assert_eq!(w("museum"), "mˈyseœm");
}

#[test]
fn consonants() {
    assert_eq!(w("school"), "sxˈol");
    assert_eq!(w("schrijven"), "sxɾˈɛivən");
    assert_eq!(w("fantastisch"), "fɑntˈɑstɪs");
    assert_eq!(w("denken"), "dˈɛŋkən");
    assert_eq!(w("politie"), "polˈitsi");
    assert_eq!(w("huisje"), "hˈœyʃə");
    assert_eq!(w("thee"), "tˈe");
    assert_eq!(w("taxi"), "tˈɑksi");
    // voiced obstruents devoice at the end of a syllable
    assert_eq!(w("hand"), "hˈɑnt");
    assert_eq!(w("heb"), "hˈɛp");
    assert_eq!(w("weg"), "ʋˈɛx");
    assert_eq!(w("wordt"), "ʋˈɔɾt");
    assert_eq!(w("handen"), "hˈɑndən");
}

#[test]
fn stops_are_unaspirated() {
    let t = &word("tak")[0];
    assert_eq!((t.aspirated, t.vot, t.short_ramp), (Some(true), Some(0.012), Some(true)));
    assert_eq!(word("dak")[0].vot, None);
}

#[test]
fn which_e_is_a_schwa() {
    assert_eq!(w("de"), "də");
    assert_eq!(w("tafel"), "tˈafəl");
    assert_eq!(w("kinderen"), "kˈɪndəɾən");
    assert_eq!(w("telefoon"), "tˈeləfon");
    assert_eq!(w("lopend"), "lˈopənt");
    assert_eq!(w("student"), "stydˈɛnt");
    assert_eq!(w("wereld"), "ʋˈeɾəlt");
    assert_eq!(w("alles"), "ˈɑləs");
    assert_eq!(w("adres"), "ˈadɾɛs");
    assert_eq!(w("september"), "sˈɛptɛmbəɾ");
    assert_eq!(w("vogeltje"), "vˈoɣəltjə");
    // -ig and -lijk
    assert_eq!(w("gelukkig"), "ɣəlˈœkəx");
    assert_eq!(w("moeilijk"), "mˈujlək");
    assert_eq!(w("big"), "bˈɪx");
    assert_eq!(w("lijk"), "lˈɛik");
}

#[test]
fn a_prefix_is_a_schwa_and_the_rest_is_a_word() {
    assert_eq!(w("gegeven"), "ɣəɣˈevən");
    assert_eq!(w("vergeten"), "vəɾɣˈetən");
    assert_eq!(w("bestaan"), "bəstˈan");
    assert_eq!(w("begin"), "bəɣˈɪn");
    assert_eq!(w("gelijk"), "ɣəlˈɛik");
    assert_eq!(w("ontmoeten"), "ɔntmˈutən");
    // no prefix where the rest would be one schwa syllable, a doubled consonant or no onset
    assert_eq!(w("geven"), "ɣˈevən");
    assert_eq!(w("beter"), "bˈetəɾ");
    assert_eq!(w("verder"), "vˈɛɾdəɾ");
    assert_eq!(w("bezig"), "bˈezəx");
    assert_eq!(w("beste"), "bˈɛstə");
    assert_eq!(w("bellen"), "bˈɛlən");
    assert_eq!(w("geen"), "ɣˈen");
    assert_eq!(w("geld"), "ɣˈɛlt");
}

#[test]
fn respelled_words_and_clitics() {
    assert_eq!(w("het"), "hət");
    assert_eq!(w("een"), "ən");
    assert_eq!(w("'t"), "ət");
    assert_eq!(w("m'n"), "mən");
    assert_eq!(w("bekend"), "bəkˈɛnt");
    assert_eq!(w("misschien"), "mˈɪsxin");
    assert_eq!(w("auto's"), "ˈɑutos");
    // a clitic has a full vowel and no stress
    assert_eq!(w("en"), "ɛn");
}

#[test]
fn stress_moves_to_a_suffix_that_takes_it() {
    assert_eq!(w("muziek"), "myzˈik");
    assert_eq!(w("natuur"), "natˈyɾ");
    assert_eq!(w("papier"), "papˈiɾ");
    assert_eq!(w("vakantie"), "vakˈɑntsi");
}

#[test]
fn every_sound_is_in_the_inventory() {
    let text = "De kleine vrouw zingt een mooi nieuw lied over de zee, het huis en de koude nacht. Gelukkig lachen jij en ik bijzonder vrolijk; misschien gaat de deur open!";
    for p in to_phrases(text) {
        for s in &p.segments {
            assert!(is_vowel(&s.ipa, BodyMix::MALE) || chimera::phonetics::inventory::phoneme(&s.ipa, BodyMix::MALE).is_some(), "{}", s.ipa);
        }
    }
}

#[test]
fn phrases_questions_and_numbers() {
    let p = to_phrases("Hallo, hoe gaat het?");
    assert_eq!(p.len(), 2);
    assert_eq!(p[0].intonation, Intonation::Statement);
    assert_eq!(p[1].intonation, Intonation::Question);
    assert_eq!(p[1].words, ["hoe", "gaat", "het"]);
    assert_eq!(nl("23"), "dɾˈi ɛn tʋˈɪntəx");
    assert_eq!(nl("100"), "hˈɔndəɾt");
    assert_eq!(nl("1.250,5"), "dˈœyzənt tʋˈe hˈɔndəɾt vˈɛiftəx kˈɔma vˈɛif");
    assert_eq!(nl("17"), "zˈevəntin");
    assert_eq!(nl("0"), "nˈœl");
}

#[test]
fn lyrics_split_where_dutch_spelling_splits_them() {
    assert_eq!(split("zitten lachen zingen"), "zit-ten-la-chen-zin-gen");
    assert_eq!(split("gegeven kinderen"), "ge-ge-ven-kin-de-ren");
    assert_eq!(split("Vader Jacob, slaapt gij nog"), "Va-der-Ja-cob-slaapt-gij-nog");
    // a hyphen says where a compound's parts are
    assert_eq!(split("op-eten"), "op-e-ten");
    assert_eq!(lyrics_to_syllables("op-eten")[1].nucleus.ipa, "e");
    let syl = lyrics_to_syllables("Vader Jacob, slaapt gij nog");
    assert!(syl[3].word_end && syl[3].phrase_end);
    assert!(syl.iter().all(|s| s.nucleus.length.is_none() && s.onset.iter().chain(&s.coda).all(|c| c.dur.is_none())));
    // ij, ui and ou move through more of the note than English's diphthongs
    assert_eq!(lyrics_to_syllables("gij")[0].offglide_share, Some(0.3));
    assert_eq!(lyrics_to_syllables("nog")[0].offglide_share, None);
}

#[test]
fn held_notes_in_lyrics() {
    let syl = lyrics_to_syllables("lie- - ve, kom");
    assert_eq!(syl.iter().map(|s| s.text.as_str()).collect::<Vec<_>>(), ["lie", "~", "ve", "kom"]);
    assert_eq!(syl[1].melisma, Some(true));
    assert_eq!(syl[1].nucleus.ipa, "i");
}

#[test]
fn latin_script_is_dutch_only_when_chosen() {
    let no_dict = |_: &str, _: bool| Vec::<Segment>::new();
    let read = |lang| lyrics_in("schijnt", &no_dict, &MandarinLexicon::new(), lang);
    assert_eq!(read(Lang::Nl).iter().map(|s| s.nucleus.ipa.as_str()).collect::<Vec<_>>(), ["ɛi"]);
    // English without its dictionary reads nothing; Dutch needs none
    assert!(read(Lang::En).iter().all(|s| s.nucleus.ipa != "ɛi"));
    // other scripts still go to their own front ends
    let mixed = lyrics_to_syllables("kom 빵야 дом");
    assert_eq!(mixed.iter().map(|s| s.text.as_str()).collect::<Vec<_>>(), ["kom", "빵", "야", "дом"]);
    assert_eq!(serde_json::to_string(&Lang::Nl).unwrap(), "\"nl\"");
}

#[test]
fn dutch_lyrics_plan_as_a_song() {
    let syl = lyrics_to_syllables("Vader Jacob, slaapt gij nog?");
    let notes: Vec<SungNote> = syl.iter().enumerate().map(|(i, s)| SungNote { midi: 60.0 + i as f64, beats: 1.0, syl: s.clone() }).collect();
    let bpm = 90.0;
    let plan = plan_song(&notes, &SongOptions { body: BodyMix::FEMALE, bpm, t0: 0.35, vibrato: 35.0 });
    assert!(plan.end > 0.35 + notes.len() as f64 * 60.0 / bpm - 0.2, "{}", plan.end);
    assert!(plan.segments.iter().any(|s| s.ipa == "ɣ"));
}
