# bbq — which profiles a new file attaches (New… takes any chosen set)

2026-12-08 · untyped plan · 12 questions (Q1–Q12) · lead: Sonnet 5.5, medium effort (the lead is also the builder: one small job)

Size: one session, about one rung-sized change to the New dialog and `new_document`; not weeks.

## Rules

- **Q1 Count.** 12 questions. (chris: "12 (Recommended)")
- **Q2 Type.** Untyped plan. (chris: "Untyped plan (Recommended)")
- **Q3 Lead.** This session's model, Sonnet 5.5, medium effort. (chris: "This session's model, medium effort
  (Recommended)")
- **Q4 The problem.** chris, word for word: "a single profile is needed, but only one. I want to be able to select any
  combination of the available profiles and only have those represented in the quad file". So: a new file targets
  exactly the profiles ticked in New…, at least one, and its `.quad` holds only those (the document's `profiles` list
  and the saved `outlines/<profile_id>.cbor`, ADR-001 item 2). Today `new_document`
  (`crates/layout/src/newpage.rs`) attaches every other built-in Supernote to a Supernote page and paper alone to a
  paper page; that goes.
- **Q5 Where.** In the New… dialog, before the page exists, so margins clear the right profiles from the start.
  (chris: "In the New… dialog (Recommended)")
- **Q6 Which profiles.** Built-ins and the user's own: Supernotes, paper sizes, and the user's own or edited profiles
  from the registry (`quadrule_profiles::active`, ADR-016). (chris: "Built-ins and mine (Recommended)")
- **Q7 Remember.** New… opens with the set ticked last time, kept between runs like the last device pick is today.
  (chris: "Yes, remember the last set (Recommended)")
- **Q8 Primary.** The first profile ticked is the primary (the file's first; its rhythm and margins lead) and the
  user can reorder the ticked rows, or make one primary. No separate "Designed on" control. (chris: "First ticked is
  primary, reorderable (Recommended)")
- **Q9 First default.** On first run nothing is ticked and Create stays off until one profile is ticked. (chris:
  "Nothing; Create stays off until one is ticked"; overruled the recommendation, Manta alone.)
- **Q10 Mixing.** Any combination, paper with Supernotes included. Margins take the strictest of every ticked profile
  (device toolbar and footer zones, paper margins), rounded up to whole rhythm units. (chris: "Any combination
  (Recommended)")
- **Q11 Page tab.** Leave the Page tab's device ticks as they are. (chris: "Leave it as is (Recommended)")
- **Q12 Anything else to protect or avoid.** Nothing more. (chris: "Nothing more"; defaults held: golden images and
  export bytes unchanged, no file format change, ADR-007's look check holds the rung open.)

## Owed

None.

## Defaulted

Settled by the lead without asking. Each has a veto.

- **Order of the list.** Supernotes, then paper sizes, then the user's own; a ticked row moves into the "ticked" order
  that sets the primary (Q8). veto: any other order.
- **Remembered set.** Stored beside today's last-device setting. A remembered single device from an older run becomes
  a set of that one. An id the registry no longer has is dropped when New… opens; if nothing is left, nothing is
  ticked (Q9). veto: keep the missing id and show it greyed.
- **Orientation.** As today: one orientation for the new page, applied to every ticked profile
  (`Profile::oriented`). veto: orientation per profile.
- **Title and rhythm.** Unchanged; the rhythm presets still lead the margins' step. veto: none.
- **Lint.** A new mixed page must pass L06 on every ticked profile, as `new_document` is tested to now. veto: none.
- **No flag.** Lands switched on in the app build, since export bytes and the file format do not change; chris's look
  check holds the rung open (ADR-007, amendment 2026-11-10). veto: ask for a flag.
- **Tests.** Headless, one `CHECK` line each: a single-profile page holds only that profile and its outlines; a
  three-profile mix keeps the ticked order and the strictest margins; an untouched New… cannot create; a remembered
  set round-trips and drops a vanished id. Golden images (`crates/render/tests/golden/SHA256SUMS`) must not change.
  veto: none.

## ADR candidates

- **Q4** "A new file targets exactly the chosen set, never the built-ins by default" (signs: overrules today's
  default and the rung 5 ruling that New… picks one device; sets a standing rule others build on). Weak: it is one
  dialog's behaviour, and rung 5's record (`docs/bbq/2026-11-10-rung-5-new-and-insert.md`, Q8) already owns the
  dialog. The lead's view: an amendment note in the rung 5 record's place, not an ADR. chris decides.

## Overruled

- **Q9** the recommendation (Manta alone) was overruled: nothing ticked at first.

## Kickoff

Sonnet 5.5 at medium effort builds this; a session on another model or effort stops and says so before doing
anything. Read `docs/bbq/2026-12-08-new-file-profiles.md`, then change `NewPage` and `new_document`
(`crates/layout/src/newpage.rs`) to take a list of profile ids (first is primary, at least one), the New dialog
(`crates/ui/src/view.rs`) to a tick list with reorder, and the remembered setting (`crates/app/src/main.rs`) to a
set. Work on `main` (AGENTS.md amendment 2026-11-09), one git command per shell call. Update `STATUS.md` and
`docs/STATUS-log.md` at the end.
