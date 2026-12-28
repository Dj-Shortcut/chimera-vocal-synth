/**
 * Dutch through the page's path: the wasm calls Speak and Sing make, and the words Speak shows
 * at the mouth.
 */
import { describe, expect, test } from "bun:test";
import { initEngine } from "./harness.ts";

await initEngine();
const { speakPhrases, lyricsToSyllables, planPhrases, MandarinLexicon } = await import("../src/wasm/engine.ts");
const { wordSpans } = await import("../src/ui/words.ts");
const male = { female: 0, child: 0 };

describe("Dutch", () => {
  test("text becomes phrases with Dutch sounds and stress", () => {
    const phrases = speakPhrases("Hallo, hoe gaat het?", "nl");
    expect(phrases.length).toBe(2);
    expect(phrases[1].segments.map((s) => s.ipa).join("")).toBe("huɣathət");
    expect(phrases[1].segments.filter((s) => s.stress === 1).map((s) => s.ipa)).toEqual(["u", "a"]);
    expect(phrases[1].intonation).toBe("question");
  });

  test("a prefix is a schwa and the rest is read as a word", () => {
    expect(speakPhrases("gegeven", "nl")[0].segments.map((s) => s.ipa)).toEqual(["ɣ", "ə", "ɣ", "e", "v", "ə", "n"]);
  });

  test("numbers beside Han characters still use Dutch, including a minus and decimal comma", async () => {
    await new MandarinLexicon().load(new URL("../public/data/mandarin.txt.gz", import.meta.url).href);
    const p = speakPhrases("你好 − 3,05 graden", "nl")[0];
    expect(p.words).toEqual(["你", "好", "min", "drie", "komma", "nul", "vijf", "graden"]);
    expect(p.segments.filter((s) => s.pitch)).toHaveLength(2);
  });

  test("each word gets its span in the plan", () => {
    const phrases = speakPhrases("De zon schijnt over het water.", "nl");
    const plan = planPhrases(phrases, { body: male, t0: 0, lang: "nl" });
    const words = wordSpans(phrases, plan);
    expect(words.map((w) => w.text)).toEqual(["de", "zon", "schijnt", "over", "het", "water"]);
    for (let i = 1; i < words.length; i++) expect(words[i].t0).toBeGreaterThanOrEqual(words[i - 1].t1 - 1e-9);
  });

  test("lyrics in NL become Dutch syllables; other scripts still go to their own front ends", () => {
    const syl = lyricsToSyllables("Vader Jacob 빵 дом", "nl");
    expect(syl.map((s) => s.text)).toEqual(["Va", "der", "Ja", "cob", "빵", "дом"]);
    expect(syl[1].wordEnd).toBe(true);
    expect(syl[1].nucleus.ipa).toBe("ə");
  });

  test("lyrics are English unless NL is chosen", () => {
    expect(lyricsToSyllables("slaapt gij nog", "en")).toEqual(lyricsToSyllables("slaapt gij nog"));
    expect(lyricsToSyllables("gij", "nl")[0].nucleus.ipa).toBe("ɛi");
  });
});
