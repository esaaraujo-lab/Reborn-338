SONG-JSON: ReBirth songs and patterns as JSON
=============================================

A ReBirth RB-338 song can be written as readable JSON, edited by hand or by a program, and
turned back into a song that ReBirth and OpenRB-338 open. This guide says what every field
means musically, so that a whole song can be composed from it alone. Section 9 is a worked
example.

    orb to-json SONG.rbs [-o OUT.json]
        Writes the song (RBS 4.x or a ReBirth 1.x song) as a song document, to standard
        output unless -o is given.

    orb from-json IN.json -o OUT.rbs [--merge-onto BASE.rbs]
        Writes the song of a document as an RBS 4.2 file. A value the document leaves out
        takes the value of a new song (section 8), or with --merge-onto the base song's.

    orb from-json --check IN.json [--merge-onto BASE.rbs]
        Checks a document and writes nothing.

A document that is refused is named with the place of the wrong value and the reason, as in

    IN.json: /patterns/303-1/A3/steps/5: "H": "H" is not a note (...)

and orb exits with code 1. `orb info` and `orb render` check the song that comes out.

In OpenRB-338, Edit > Copy Pattern puts one pattern on the clipboard in this format
(section 7), and Edit > Paste Pattern reads it back.

The JSON Schemas of the two documents are published, so an editor that knows JSON Schema
completes and checks them:

    https://pingw33n.github.io/OpenRB-338/schema/song-v1.json      the song document
    https://pingw33n.github.io/OpenRB-338/schema/pattern-v1.json   the clipboard document


1. What a document keeps
------------------------

A document keeps what the song sounds like and what `orb info` shows. It does not keep the
bytes of the file: `orb from-json` always writes an RBS 4.2 file, which plays the same as the
song the document came from. A ReBirth 1.x song or an older RBS file becomes an RBS 4.2 song.

Data that plays no part is left out: unused bytes of the file, and song events ReBirth itself
ignores (an unknown control, a value out of range, an event after bar 1000). A value that
plays the same as a named one is written as that name.


2. The song document
--------------------

    {
      "$schema": "https://pingw33n.github.io/OpenRB-338/schema/song-v1.json",
      "info":     the song information (File > Info)
      "mod":      the mod (drum kit and look) the song names
      "global":   tempo, shuffle, mode, sound model, loop
      "mixer":    master, compressor and PCF placement, the four channels
      "effects":  delay, PCF, distortion, compressor
      "devices":  the knobs and switches of the four machines
      "patterns": the 32 patterns of each machine
      "song":     the song tracks: what changes when, in song mode
    }

"$schema" says what the document is. It is the only key a document must have; every other
key may be left out.

Values. A knob is a whole number, normally 0 to 127 (a document also takes 128 to 255, as a
file may hold them; orb clamps such a value to 127 at its table lookup -- the 303's resonance
everywhere, through `live_value`, where ReBirth scales it unclamped outside the filter-row
lookups). Write 0 to 127. A switch is written by its name
(true, "saw", "A3"); a value no name stands for is written as its number in the same
place. Text holds Latin-1 characters only.


2.1 "info"

    title          The window title, at most 40 characters.
    text           The song information text, at most 400 characters; "\n" is a line break.
    web_page       A web address shown with the text, at most 100 characters.
    show_on_open   true: ReBirth shows the information when the song opens.
    copyright      A copyright line, at most 128 characters.


2.2 "mod"

    name   The mod the song plays: its drum sounds and its look. "Standard ReBirth" is the
           built-in kit. At most 64 characters.
    ftp    Where the mod can be downloaded.
    www    The mod's web page.


2.3 "global"

    mode      "pattern": the machines play their selected patterns over and over and the song
              tracks are ignored. "song": the song tracks play (section 6).
    tempo     Beats (quarter notes) per minute, at most 3 decimals: 128, 97.3.
    shuffle   The swing, 0 (none) to 127 (the panel's range), for the patterns whose own
              "shuffle" is true: the second 16th of each 8th note comes shuffle/6 ticks
              late (rounded down; an 8th is 96 ticks, a 16th 48). Up to 255 is taken and
              swings further.
    vintage   false: the ReBirth 2.0 sound. true: the "Vintage ReBirth Synth Sound" of the
              303s and of the mixer's delay sends.
    loop      {"on": true, "start": POSITION, "end": POSITION}. In song mode with "on",
              playback jumps from "end" back to "start". `orb render`, and ReBirth's Export
              Loop as Audio File, render exactly from "start" to "end", whether the loop is on
              or not.

POSITIONS are written "bar.step": the bar counted from 1, as ReBirth's bar display counts,
and the step from 1 to 16 (a 16th note; a bar is four beats). A "+" after the step is the
second 32nd note of that step. "5.1" is the start of bar 5, "5.3+" is a 32nd note after the
third step of bar 5. No leading zeros.


2.4 "mixer"

    master     The master level, 0 to 127.
    comp       Where the compressor sits: "off", "master" (on the whole mix) or a channel:
               "303-1", "303-2", "808", "909".
    pcf        Where the PCF (pattern-controlled filter) sits: "off" or a channel.
    channels   One object per channel: "303-1", "303-2", "808", "909".

A channel:

    enabled      false mutes the channel (a song track cannot change it).
    level        The channel's volume, 0 to 127.
    pan          0 left, 64 center, 127 right.
    delay_send   How much of the channel goes to the delay, 0 to 127.
    dist         true: the distortion is on this channel.
    reverb_send  How much of the channel goes to the reverb, 0 to 127.


2.5 "effects"

"delay":

    enabled    true or false.
    steps      The delay time, 1 to 32 steps of "mode".
    mode       "sixteenths" (a step is a 16th note) or "triplets" (a step is a 16th-note
               triplet, a third of a beat). 3 sixteenths is a dotted eighth.
    feedback   How long the echoes go on, 0 to 127.
    pan        Where the echoes sit, 0 left to 127 right.

"pcf", the pattern-controlled filter. It filters the one channel that "pcf" under "mixer"
names:

    enabled     true or false.
    frequency   The filter's cutoff, 0 to 127.
    resonance   0 to 127.
    amount      How far each hit of the filter's rhythm opens it, 0 to 127.
    wave        Which of the 55 filter rhythms plays, 0 to 54.
    decay       How fast each hit closes again, 0 to 127.
    mode        "lowpass" or "bandpass".

"dist", the distortion. It acts on the channels whose "dist" is true:

    enabled   true or false.
    amount    The drive, 0 to 127.
    shape     The curve, 0 to 127; 0 is a hard clipper.

"comp", the compressor. It acts where "comp" under "mixer" puts it:

    enabled     true or false.
    amount      How much it compresses, 0 to 127.
    threshold   The level it starts at, 0 to 127.


2.6 "devices"

The knobs and switches of the four machines as pattern mode plays them. In song mode the song
tracks set them instead (section 6).

Every machine has:

    enabled   false silences the machine; a change takes effect at the next bar line.
    pattern   The pattern that plays, "A1" to "D8" (section 3).

"303-1" and "303-2", two bass synthesizers:

    waveform    "saw" or "square".
    tune        64 is in tune; 0 and 127 are an octave down and up, in semitone steps.
    cutoff      The filter's cutoff.
    resonance   The filter's resonance.
    env_mod     How far each note's envelope opens the filter.
    decay       How fast the envelope closes.
    accent      How much an accented step adds.

"808", a drum machine:

    accent_level                 How much louder an accented step is.
    bass_level, bass_tone, bass_decay
    snare_level, snare_tone, snare_snappy (the snare wires)
    low_tom_level, low_tom_tuning, low_tom_selector
    mid_tom_level, mid_tom_tuning, mid_tom_selector
    hi_tom_level, hi_tom_tuning, hi_tom_selector
                                 A selector of 0 plays the tom, any other value the conga.
    rim_shot_level, rim_shot_selector   0 rim shot, any other value claves.
    clap_level, clap_selector           0 hand clap, any other value maracas.
    cow_bell_level
    cymbal_level, cymbal_tone, cymbal_decay
    open_hihat_level, open_hihat_decay
    closed_hihat_level

"909", a drum machine:

    accent_level
    bass_level, bass_tune, bass_attack, bass_decay
    snare_level, snare_tune, snare_tone, snare_snappy
    low_tom_level, low_tom_tune, low_tom_decay
    mid_tom_level, mid_tom_tune, mid_tom_decay
    hi_tom_level, hi_tom_tune, hi_tom_decay
    rim_shot_level, clap_level
    hihat_level                  Both hi-hats.
    closed_hihat_decay, open_hihat_decay
    crash_level, crash_tune, ride_level, ride_tune
    flam_interval                The time between the two hits of a flam.

As in ReBirth, the 909's mid tom takes the low tom's decay in pattern mode: "mid_tom_decay"
under "devices" shows the value that plays, and only a song track event changes it.


3. Patterns
-----------

Each machine has 32 patterns in four banks, A to D, of eight: "A1" to "A8", "B1" and so on
to "D8". "patterns" holds, for each machine, an object of patterns by name. `orb to-json`
writes all 32, an empty one as {}.

A pattern:

    length    How many steps it plays before it starts over, 1 to 16 (left out: 16).
              On the clipboard it is 1 to 16. A song document also takes 0 and 17 to 255,
              as a file may hold them; write 1 to 16. With 17 to 255 the pattern lasts
              that many steps before it starts over. As in ReBirth, each step after the
              16th reads the bytes that follow the pattern -- the next patterns, then the
              machine's live parameter block (orb's `object_byte`; past the live block
              orb reads zeros, where ReBirth reads its run-time state). A pattern of
              length 0 faults the render (`Fault::PatternZeroLength`), as ReBirth's
              divide by zero does, and repeats on every later block
              (adaptado de OpenRB-338 ca7e3b1, pingw33n,
              GPL-3.0).
    shuffle   true: the global shuffle swings this pattern (left out: false).
    steps     A 303's 16 steps (section 4).
    lanes     A drum machine's instruments, each with 16 steps (section 5).

All 16 steps are written, also the ones past the length. Left out, "steps" is 16 rests and a
lane is silent.


4. 303 steps
------------

"steps" is a list of exactly 16 steps, one per 16th note. A step is written

    [.]NOTE[^][v][!][~]

  NOTE   C C# D D# E F F# G G# A A# B C'  - the 13 keys of the 303's keyboard, from C up to
         the C an octave above (C'). Db Eb Gb Ab Bb are read as C# D# F# G# A#.
  ^      the note an octave up.
  v      the note an octave down (^ and v together cancel).
  !      accent: louder, with a brighter filter sweep (how much: the "accent" knob).
  ~      slide: the note glides into the next step's note and the two notes tie. Acid lines
         are notes that slide into accented notes.
  .      in front: a rest. No note sounds, but the rest keeps its note and marks, because they
         still count: a slide that follows starts from that note. "." alone is a plain rest.

Examples: "C", "D#!" (an accented D#), "G^~" (G an octave up, sliding into the next step),
"." (a rest), ".A" (a rest that keeps A).


5. Drum lanes
-------------

"lanes" holds the instruments, each a string of exactly 16 steps. Spaces do not count; to-json
groups the steps by four: "x... x... x... x...".

808 lanes:

    ac   accent: every instrument of the step plays louder ("accent_level").
    bd   bass drum        sd   snare drum
    lt   low tom (or conga)   mt   mid tom (or conga)   ht   high tom (or conga)
    rs   rim shot (or claves)     cp   hand clap (or maracas)
    cb   cow bell         cy   cymbal
    oh   open hi-hat      ch   closed hi-hat

An 808 step is "." (off) or "x" (on).

909 lanes:

    ac   accent           bd   bass drum        sd   snare drum
    lt   low tom          mt   mid tom          ht   high tom
    rs   rim shot         cp   hand clap
    ch   closed hi-hat    oh   open hi-hat
    cc   crash cymbal     rc   ride cymbal

A 909 drum step is one of

    .   off
    x   a soft hit
    X   a loud hit
    f   a soft hit with a flam (a second hit "flam_interval" later)
    F   a loud hit with a flam
    g   the flam's second hit alone

The 909's "ac" lane is "." (off) or "X" (accent, as ReBirth's panel sets it); "x" is a weaker
accent some songs hold. A song with another accent value (some hold 32) writes that lane as a
list of 16 steps with numbers: ["X", ".", 32, ".", ...].


6. The song tracks (song mode)
------------------------------

"song" holds nine tracks: "mixer", "303-1", "303-2", "808", "909", "delay", "dist", "pcf"
and "comp". A track is an object of positions (section 2.3); at each position, an object of
the controls that change there and their new values:

    "303-1": {
      "1.1": {"enabled": true, "pattern": "A1", "cutoff": 40},
      "3.1": {"cutoff": 52},
      "3.9+": {"cutoff": 64},
      "5.1": {"pattern": "A2"}
    }

- A machine's track takes the controls of "devices" (section 2.6). "enabled" mutes or unmutes
  the machine, and "pattern" changes its pattern; both take effect at the next bar line, so
  write them at the start of a bar ("5.1"). Every knob and switch can change at any position.
  A track takes knobs 0 to 127, patterns "A1" to "D8" and switches by their names.
- The "mixer" track takes "comp" and "pcf" (where they sit, section 2.4), and for each
  channel "303-1.level", "303-1.pan", "303-1.delay_send", "303-1.dist" and
  "303-1.reverb_send", the same with
  "303-2", "808" and "909". The master level and the channels' "enabled" cannot change in a
  song.
- The effect tracks take the controls of section 2.5 ("steps" 1 to 32 on "delay").
- A value holds until the next change.
- When a song starts, every control without an event at "1.1" takes its value of a new song
  (section 8), not the value under "devices", "mixer" or "effects": those are pattern mode's.
  So a song writes its starting values at "1.1".
- Positions go up to bar 1000. `orb render` renders the loop (section 2.3).
- In pattern mode the tracks are kept but do not play.


7. The clipboard document (Edit > Copy Pattern)
-----------------------------------------------

    {
      "$schema": "https://pingw33n.github.io/OpenRB-338/schema/pattern-v1.json",
      "device": "909",
      "length": 16,
      "shuffle": false,
      "lanes": {
        "ac": "X... .... X... ....",
        "bd": "X... x... X... x...",
        "sd": ".f.. x... .... x...",
        "lt": ".... .... .... ....",
        "mt": ".... .... .... ....",
        "ht": ".... .... .... ....",
        "rs": ".... .... .... ....",
        "cp": ".... F... .... ....",
        "ch": "x.x. x.x. x.x. x.x.",
        "oh": ".... .... .... ....",
        "cc": "g... .... .... ....",
        "rc": ".... .... .... ...."
      }
    }

"device" is "303" (it pastes into either 303), "808" or "909". The rest is a pattern
(section 3) with a length of 1 to 16. Without "$schema" and "device" it is a pattern of a
song document: a pattern copied in OpenRB-338 can go into a song document, and Paste Pattern
also takes a pattern copied out of a song document, for the row it pastes into.

In both documents a key written twice in one object is an error.


8. A new song
-------------

What a document leaves out (without --merge-onto) is the value of a new song:

    global    pattern mode, tempo 120, shuffle 64, the loop from "1.1" to "2.1" and off,
              the ReBirth 2.0 sound; the built-in kit ("Standard ReBirth"); no text.
    mixer     master 100; every channel enabled, level 100, pan 64, no delay send, no
              distortion; the compressor and the PCF "off".
    delay     on, 3 sixteenths, feedback 80, pan 64.
    pcf       on, frequency 70, resonance 64, amount 40, wave 24, decay 90, "lowpass".
    dist      on, amount 70, shape 0.
    comp      on, amount 70, threshold 64.
    303s      on, pattern "A1", "saw", tune 64, cutoff 20, resonance 90, env_mod 20,
              decay 100, accent 64.
    808       on, pattern "A1", accent_level 40, cymbal_tone 0, cymbal_decay 100,
              open_hihat_decay 100, the selectors 0, the other levels 100, the other tones,
              tunings, decays and snare_snappy 64.
    909       on, pattern "A1", accent_level 32, every decay 127 but closed_hihat_decay 32,
              flam_interval 64, the levels 100, the tunes, tones, attack and snappy 64.
    patterns  all empty, length 16.
    song      no events.

The effects only sound where the mixer sends them: a delay send, a "dist" channel, the
"comp" and "pcf" placement.


9. A worked example
-------------------

Eight bars at 128 BPM in song mode, looped: an acid line on the first 303 with a filter that
opens bar by bar, the 808 playing a beat with a fill in bar 8, the second 303 and the 909
silent. Everything not written takes the value of a new song (section 8).

    orb from-json example.json -o example.rbs
    orb render example.rbs -o example.wav

```json
{
  "$schema": "https://pingw33n.github.io/OpenRB-338/schema/song-v1.json",
  "info": {"title": "Acid Sketch", "text": "Eight bars of acid.\nWritten as JSON."},
  "global": {
    "mode": "song",
    "tempo": 128,
    "shuffle": 30,
    "loop": {"on": true, "start": "1.1", "end": "9.1"}
  },
  "mixer": {"comp": "master"},
  "patterns": {
    "303-1": {
      "A1": {"length": 16, "shuffle": true,
             "steps": ["C", "C^!", ".", "D#~", "D#", ".G", "F!", "G~",
                       "C'", ".", "A#v", "A#", "C!", ".", "G^~", "F"]}
    },
    "808": {
      "A1": {"length": 16, "lanes": {
        "ac": "x... .... x... ....",
        "bd": "x... x... x... x...",
        "sd": ".... x... .... x...",
        "ch": "x.x. x.x. x.x. x.x.",
        "oh": "..x. ..x. ..x. ..x."
      }},
      "A2": {"length": 16, "lanes": {
        "ac": "x... .... x... x.x.",
        "bd": "x... x... x... x.x.",
        "sd": ".... x... ..x. xxxx",
        "cp": ".... x... .... x...",
        "ch": "x.x. x.x. x.x. ...."
      }}
    }
  },
  "song": {
    "mixer": {
      "1.1": {"303-1.level": 100, "303-1.delay_send": 40, "808.level": 115}
    },
    "303-1": {
      "1.1": {"enabled": true, "pattern": "A1", "cutoff": 30, "resonance": 100,
              "env_mod": 70, "decay": 60, "accent": 90},
      "3.1": {"cutoff": 45},
      "4.1": {"cutoff": 60},
      "5.1": {"cutoff": 75},
      "6.1": {"cutoff": 90},
      "7.1": {"cutoff": 70, "resonance": 110}
    },
    "303-2": {"1.1": {"enabled": false}},
    "808": {
      "1.1": {"enabled": true, "pattern": "A1"},
      "8.1": {"pattern": "A2"}
    },
    "909": {"1.1": {"enabled": false}},
    "delay": {"1.1": {"steps": 3, "feedback": 50}}
  }
}
```

To change an existing song instead, write only what changes (a few patterns, the tempo) and
merge it:

    orb from-json changes.json --merge-onto song.rbs -o new.rbs
    orb info new.rbs
    orb render new.rbs -o new.wav
