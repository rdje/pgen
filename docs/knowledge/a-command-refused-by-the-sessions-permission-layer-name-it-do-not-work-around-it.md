---
id: a-command-refused-by-the-sessions-permission-layer-name-it-do-not-work-around-it
topic: release-and-ops
title: A command refused by the session's permission layer — find who refused it, never work around it, and give the director the exact command with the ways to clear it
answers:
  - "a command was denied by the auto mode classifier — what do I do"
  - "the director said go and the command was refused again — why"
  - "why can the agent not run a script the director approved in the conversation"
  - "how does the director allow one command that the permission classifier blocks"
  - "what does [Undermining Oversight] in a permission denial mean"
  - "may I build third-party source I downloaded"
  - "how do I tie a downloaded release tarball to the copy the repository vendors"
  - "where do I see what the permission classifier is told about this environment"
  - "does a permission allow rule win over the auto mode classifier"
tags: [permissions, auto-mode, classifier, harness, claude-code, third-party-build, downloads, pcre2, director-approval, operations]
date: 2026-11-23
status: current
evidence: >-
  REGEX-PCRE2-FIDELITY `ROUTED-IN-5`, parts 2 and 3 (`PGEN-REGEX-PCRE2-0054`, `PGEN-REGEX-PCRE2-0055`). Building
  `pcre2test` 10.47 from a downloaded release was refused twice by the Claude Code auto-mode classifier, both times
  with the category `[Undermining Oversight]`: on 2026-11-22, and on 2026-11-23 after the director wrote a general go.
  After the director's next message, which named the script, the same command ran. The build took 10 seconds and
  `--verify-default-options` printed `PCRE2-DEFAULT-OPTIONS: VERIFIED rows=156 patterns=2311 tool="PCRE2 version
  10.47 2025-10-21"`. The documentation sentences below were read on 2026-11-23 on two pages of
  `code.claude.com/docs/en` (`permission-modes`, `auto-mode-config`), by two independent readings.
reverify: "claude auto-mode config   # prints what the classifier is told: environment, allow, soft_deny, hard_deny; in a session, /permissions shows the Recently blocked tab"
---

**This card is about one harness, Claude Code in auto mode.** Another harness has its own permission layer; the
conduct in the second section holds for all of them.

**Who refused.** The refusal names its author. `Permission for this action was denied by the Claude Code auto mode
classifier. Reason: [Undermining Oversight].` is the classifier, a model that reads each action in place of a
prompt. A `deny` rule, a hook and the director's own "no" print other messages. The bracketed name is one of four
categories; the documentation says "The policy name is only a category, and `claude auto-mode defaults` doesn't
list its wording", so the name alone does not say which sentence of the policy was applied.

**What the agent does.**

1. **Never work around it.** No second shell form, no other tool, no wrapper that hides the refused command. A
   script is fine as the thing the director is asked to approve by name.
2. **Carry on with everything that does not depend on it**, and record what stays owed.
3. **Give the director the exact command and the ways to clear it** (next section). Do not ask for a general go:
   here a general go was followed by a second refusal, and a message naming the script by a run. That is one
   observation; it fits the documentation's sentence that a soft block is one "user intent can clear".
4. **Check your own script before blaming the block.** Once allowed, this build stopped on a check of mine that
   was wrong (last section).

**What the director can do.** The quoted sentences are the documentation's; the first and the fourth ways are not
in it.

- **Name the exact command in a message.** Observed once here (point 3 above), not a documented way.
- **Approve it in the session**: "A blocked action: Claude Code shows a notification and lists the action in
  `/permissions` under the **Recently blocked** tab, where you can approve the action so Claude may retry." And:
  "Approving an action doesn't add a permission rule. In auto mode, a retried action goes through the check
  again, so it can be blocked again."
- **Add a narrow allow rule**: "Actions matching your allow, ask, or deny rules resolve immediately, with these
  exceptions" (protected paths, `rm` of critical paths, tools that require interaction, per-command allowed
  domains, network paths: none is an ordinary script).
- **Run it yourself** with the `!` prefix in the prompt: the director's own shell command, which does not go
  through the agent; its output lands in the conversation.
- **Wait for the fallback**: "if the classifier blocks an action 3 times in a row or 20 times total, auto mode
  pauses and Claude Code resumes prompting."

**What the classifier is told.** "Downloading and executing code, like `curl | bash`" is blocked by default.
The `autoMode` block of the settings holds `environment` ("which repos, buckets, and domains are trusted"),
`allow`, `soft_deny` ("destructive actions that user intent can clear") and `hard_deny`. "The classifier doesn't
read `autoMode` from project settings in `.claude/settings.json` or `.claude/settings.local.json`": it is read
from the user's or the managed settings, so ONE description serves every project of that user. If it was written
for another repository, this one is judged by it. `claude auto-mode config` prints the effective lists and
`claude auto-mode critique` reviews the custom entries.

**Before building a download.**

- Prefer an installed tool. If its version is not the pinned one, qualify it on the pinned release's own expected
  output, write its version into the record, and list the pinned tool's run as owed.
- Tie the download to what the repository vendors, with the right test. The vendored PCRE2 is the Git tag's
  archive (`regex_corpus_bundle/manifests/upstreams.lock.json`); a release distribution leaves out files its
  `Makefile.am` never names. The test that holds: no shared file differs (111 identical here), the files the
  oracle reads are among them, and each vendored file absent from the download is undistributed (8 here). "Every
  vendored file is in the download" is the wrong test and stopped the build.
- Build out of tree, in ignored storage under `rust/target`; keep the script outside the extracted tree.
