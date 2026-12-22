# Joseph's Windows control preview (JW 0.3.3)

This experimental fork keeps the upstream 0.3.0 engine and uses Windows
Installer version 0.3.3 to distinguish and upgrade the earlier MSI. Only
install the fork artifact after its Windows tests and a safety review pass.
It is unsigned; do not disable Windows security or run it as administrator.

The 0.3.2 preview carries accepted per-task Drive consent into the session handshake; no consent or owner-verification gate is removed.
The 0.3.3 preview reports live Windows UIA focus in consented full-screen Drive,
without reading field values. Unknown focus and confirmation-required actions
still stop. Background remains bound to a restored, visible app; keep it tiled
beside the terminal. Obstructed clicks that posted nothing can be replanned;
partial posts still stop.

## Setup

1. Download the MSI from the successful **Windows Drive preview** run in
   this fork's Actions tab. The ZIP includes a SHA-256 checksum. Close old
   Freefall and its brain before installing. The MSI upgrades 0.3.0 through 0.3.2.
2. In Windows **Edit environment variables for your account**, add user
   variables `GEMINI_API_KEY` (your own key, never email it) and
   `FREEFALL_PROVIDER` = `gemini:gemini-3.1-flash-lite` (the repo's current
   Gemini default; confirm that your AI Studio account offers this model).
   Start a fresh Freefall after changing variables. Free-tier quota and
   data-use terms vary; verify them with Google. Do not share sensitive
   screen content, financial accounts, or credentials with the model.
3. Start Freefall from Start. Plan only is default; Background binds to
   one running app; Drive is experimental, takes over input, and requires
   typing YES for each individual task. Recipient consent is separate.
   If an old or unverified brain is running, close it and start again.
   Esc twice stops a task; your input interrupts. An elevated window may
   prevent stop hooks from reaching the client; do not automate elevated apps.
   Close Freefall and its brain when done. No new voice-input UI is included.

## Staged laptop review (not implied by CI)

- Plan: ask for a harmless Notepad task; confirm nothing moves or types.
- Background: open Notepad, bind to notepad, type a short harmless sentence;
  confirm the pointer does not move.
- Drive: on an empty disposable Notepad document, consent, click, type,
  select and delete; refuse a second task and confirm it does not run.
  During a longer harmless task, press Esc twice and confirm keys release.
- On a nonsensitive public Chrome page, test click/search/scroll and taking
  over with the mouse. Stop if the task does not yield.
- Use the repository's disposable fixture to test password refusal and
  destructive shortcut refusal; never test against a real password or file.
- Confirm missing/wrong API key and stopped brain cases show a useful error.
  Do not paste the key into a task, issue, PR, email, or chat.

A Windows runner can exercise the fixture/OS APIs and MSI, but does not
prove the particular laptop, model account, or voice support. Keep this
preview out of normal use until the above staged checks are successful.
