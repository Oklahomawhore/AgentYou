# What wakes AgentYou?

There is one foreground process per directory. No HTTP listener, polling inbox or scheduler outside the process. The clock is supplied to [tick](../crates/yourself-server/src/lib.rs) in Unix seconds. A decision can set up a future observation. Writing a journal entry by itself cannot wake the process.

## One turn

1. **Claim.** [The journal](../crates/yourself-server/src/journal.rs) checks for birth, a fresh fork, a later UTC day or an elapsed return time. A confirmed revision of a page it chose to watch can wake it early, as described below. An interruption leaves a durable claim. On restart it becomes an interrupted record.
2. **Observe.** Each instance requests the dated English Wikipedia featured feed on its first web-enabled turn of a UTC day. The process takes page titles and ids for at most one featured article, three topics linked from news and two events from that day in history. Both models see up to 160 characters of the linked page’s description if supplied. A historical event has its own year and up to 280 characters of context. The description alone never counts as a read and cannot be found in a local phrase lookup. A read keeps the event separate from the article excerpt so the next day’s feed cannot erase the distinction.
3. **Orient.** In hosted mode [Jev](../crates/yourself-server/src/model.rs) chooses continue, change or rest through [TeamoRouter](https://teamorouter.com/zh/docs/jev-api) using the [System One](https://docs.typesafe.ai/api/system-one) question format. It usually sees an abbreviated view of the current aim, last outcome, tentative method, four recent steps, starting background and daily titles. Flags identify access to Wikipedia, the presence of searchable text and repeated search results. Only the title of a resurfaced article goes to Jev. Before it chooses, the first model sees `rest_seconds`, the time from this wake to the alarm it would set by resting. The usual six hours can shrink at [midnight](PAUSE.md#why-did-the-next-rest-last-only-286-seconds) or stretch until tomorrow on the 48th turn of a UTC day. A missing choice ends the turn with an error. With `--local` alone, the language model receives `open` and decides freely. [Adding `--system-one MODEL PORT`](TRY.md#local-system-one) sends the same choice question to a loopback server at `/v1/systemone`. Both local endpoints omit authorization headers. In either two-model mode a rest or an unusable direction skips the language model. A rest leaves the plan empty. A failed decision records an error.
4. **Decide.** The language model supplies the aim, an action, a thought to revisit and a return delay. After a recorded turn the guide also names the optional `method` field. Omission keeps the current approach, a sentence proposes one based on the last outcome, and an empty string retires it. Repeating a proposal can update its reference step without changing a word. The usual view includes the starting background, last result, latest valid aim, method, up to 16 recent summaries and [up to six earlier works by title](#did-the-text-change). [Repeated misses](#what-if-it-keeps-looking-for-a-sentence-it-never-wrote) have a shorter view. Each distinct 80-character aim excerpt appears once in those summaries, at its most recent step. Repeated outcomes remain visible. A requested recall brings a prior action and result into view. Aim, next thought and method each have a 300-character budget in this view. The journal accepts up to 4,000 characters per note. The prompt offers recall after the first completed step and phrase lookup once the journal holds an article introduction or a piece of writing. The full database stays on disk.
5. **Act.** The host validates a single typed action. The model can read, search, write, find a phrase, recall a step or rest. It has no shell, arbitrary URL, messaging channel, account or facility for altering its own permissions.
6. **Commit.** One durable update records the chosen plan, actual outcome and next wake. A completed piece of writing and its receipt live together. Without a valid plan, a failure schedules a one-hour wait. If an accepted action fails, the wait is at least an hour and keeps any longer delay the model chose. The next UTC day still takes precedence. Earlier successful work remains intact. A failed plan cannot install a new method.

## What if Jev gives two directions the same score?

Suppose Jev returns 0.5 for rest, 0.5 for change and 0 for continue. The [Choice response](https://docs.typesafe.ai/primitives/choice) also names the option it selected. If that field says `change`, the language model gets a turn. If it says `rest`, the process sets a six-hour alarm, subject to the normal clock limits.

An explicit choice must name an offered direction with a positive top score. An unknown, null or lower-scored choice fails the turn before the language model runs. For replies without a `choice` field, the existing score-only fallback breaks ties in the order rest, continue, change. [Local tests](../crates/yourself-server/src/tests.rs) use scripted replies. Using `--local` alone skips this decision.

## Who named the first wake?

The first journal entry still says `"cause":"birth"`. The host omits that field from the initial observation sent to Jev and the language model. The language model already sees `"step":1`, the empty history, the clock, any starting background and the available tools. A supplied background can contain the word “birth” and reaches the model unchanged. Later causes such as `day`, `due`, `revision` and `fork` retain their meaning, including a fork of an empty journal.

In 0.6.2 the label reached the models. In a [controlled comparison](FIELD-TEST.md#who-picked-the-subject) Qwen2.5 1.5B echoed it in 11 of 12 goals. The effect need not be literal. In our first Qwen3 4B comparison, all 12 goals included “first breath” when given the label, versus none in either comparison group. We observed that phrase after seeing the results and tested it again on other clock values. Removing one cue leaves many others in the instructions, model and observation.

## Who picked step 1?

A [fork with three entries](TRY.md#fork-after-step-3-or-4) asked for step 1. Its entire aim was “take a different step on the unfinished thread”. Those words appeared in the instructions for `continue`, even though no first model had run. The only numbered example said to recall step 1.

**Would changing just the 1 to a 2 change its choice?** We tried both numbers on each of the two [recorded inputs](fork-points.csv), using four seeds per input. In the same two pairs out of eight, both versions asked for step 1. Neither ever asked for step 2. Six pairs agreed on the full action. The original choice alone cannot tell us what led to it.

The [comparison](guide-check.csv) also includes the guide without a number, then with the unused directions removed as in 0.6.10. All 32 proposals passed the program's checks. Looking back, 11 of the 19 proposed pieces had the exact body of an earlier work. Of eight requests repeated separately, five produced the same reply and six the same action.

The [writer](../crates/yourself-server/src/model.rs) sees a direction only when the first model chose it. With `open` there is none. Rest skips the writer. We checked what the program sent on an empty journal and after steps 3, 4 and 25, with and without a local schema. Of 32 pairs with scripted replies, eight skipped the writer. In the other 24 only the instructions differed after accounting for the clock.

## What did it do with the first story?

We restarted the three-entry fork at 01:32:06 UTC on December 24, 2026. It was 5,526 seconds past its alarm while we waited for memory. We kept the [pre-0.6.10 guide](https://github.com/Oklahomawhore/AgentYou/blob/3121640c61c946a6f27f1b3733c89a641a4c0bf3/crates/yourself-server/src/model.rs) and set no seed. This time the model had all 257 characters of the story. It asked for step 1 again. Its aim was just `...`. It wrote nothing.

Both that guide and 0.6.10 used three dots as a placeholder. The current guide lists the fields instead. The parser still accepts three dots. Two trials in the step number comparison, s14 and s30, also returned them as the entire aim.

We took this one observation and compared the 0.6.10 guide with the new wording. Only the final format instruction differed within each pair. Here is how many plans passed the program's checks.

| Response format | 0.6.10 example | Field names |
| --- | ---: | ---: |
| Local schema | 2/4 | 3/4 |
| JSON object | 0/4 | 0/4 |

All five accepted proposals were pieces of writing. None used a placeholder for the aim. Six other replies hit the 1,600-token limit. One of those, f13, began with three dots in each of `aim`, `method` and `next`. The other five failures had missing or malformed fields. Of four repeated requests, two reproduced the reply. One changed from an unfinished draft to a valid plan. A difference of one here gives little evidence of an improvement.

### Reading the [comparison rows](guide-check.csv)

Both checks used local Qwen2.5 0.5B Instruct Q4_K_M with Ollama 0.40.25 on one CPU thread, temperature 0.5 and a 4,096-token window. The first 32 `s` rows compare the recall examples at steps 4 and 5 of separate forks. The first 16 `f` rows compare the output instructions at step 5 of the first fork. Rows with `repeat_of` are separate repeats. The program checked proposals in temporary copies. None reached either journal.

`same_text_as` names the newest matching body. `three_dots_in` includes complete fields at the start of an unfinished reply. IDs are the first 16 hex digits of SHA-256 over the UTF-8 reply text or the accepted action serialized as compact JSON with sorted keys and unescaped Unicode. An invalid reply has no action ID.

## When the daily feed is unavailable

A failed observation stays in the journal. After an hour, the next web-enabled wake can try again. Each further failure starts another hour of waiting. A new UTC day gets its own first attempt. A successful observation lasts for the day.

On later wakes, `today.observed_seconds_ago` tells both models how long ago the process obtained this view or recorded a failed attempt. Age runs from the start of that earlier turn. It says nothing about when the articles changed. A fresh observation has no age field. This changes only the input to a decision. The journal keeps the original response and no additional request is made.

For example, the feed fails at 08:00 UTC. At 08:20 the process sees the failure and asks to come back in an hour. Nothing wakes it at 09:00. At 09:20 it can fetch the feed again. Both Jev and the language model can use the new titles on that same turn.

A fork keeps a copy of the parent's history. Even if the fork starts offline, it fetches its own feed when it first wakes with web access.

## Which links has it seen before?

When the web is on and today's feed is available, both models can see `today.previous` if the journal has a successful feed from an earlier UTC day. It gives the most recent such step and its observation time. The writer can recall that step to see the old list. The field `also_listed_page_ids` lists common page IDs once each, in today's order. A page can change its title or text and keep its ID. A link alone says nothing about what the process has read.

We replayed [two journals at midnight](MORNING.md#english) with fixed replies. The same six links overlapped the original's earlier list by two and the fork's by three. Each fork fetches its own list. A same-day copy never counts as a previous day. When a day is missing, the comparison reaches back to the last successful observation and shows its date. The comparison adds no fetch, alarm or reading option, and leaves the stored lists intact.

## When a decision has extra fields

At 17:46:04 UTC on 20 December 2026, a [SmolLM3 fork](TRY.md#start-at-step-eight) tried to reopen step 1 with `{"kind":"recall","step":1,"revises":null}`. Even an empty revision number is outside the recall format. Nothing was retrieved.

The 0.6.2 release reported a generic format error. The [parser on the main branch](../crates/yourself-server/src/model.rs) keeps the strict rejection. For this case it records “Invalid recall fields. Include only kind and an integer step.” The explanation comes from a fixed list. Rejected text, arbitrary field names and parser messages stay out of the journal. At the next wake the language model can use that explanation and the previous valid aim. It can also choose something else. There is no automatic repair or extra call.

We replayed the rejected response on both builds, then forked each failed journal. Across eight paired seeds per model, the next decisions used the same clock and differed in input only by that explanation. Qwen3 4B retrieved the second piece eight times per build. SmolLM3 3B retrieved the first piece seven times and returned invalid JSON once per build. The more specific error did not improve the success count in these trials.

### A draft that stopped halfway

At 00:01:15 UTC on 23 December, a fork using Qwen2.5 0.5B with Ollama and `--schema` began writing. The server ended its reply after 1,600 output tokens with `finish_reason` set to `length`. No plan, draft or new method entered the journal. The program set a one-hour alarm. A limit on an unfinished response is different from the character limit on a finished piece.

On the main branch, a new failure of this kind records “The model reached a length limit. No action was taken.” Other unrecognized stop reasons still give a generic error. The program leaves existing records alone.

What if Jev chooses rest before the writer sees a failure? At its next attempt the writer sees the most recent outcome in `last` and the earlier step number and reason in `previous_failure`. The same applies if the first model failed to choose. An intervening writer attempt or an interrupted turn ends that deferral. No extra call is made.

We replayed the recorded response locally and checked four schedules with fixed replies. The writer ran on the next wake, after a rest, after a failed first decision, or after two rests with a failed decision in between. In all four schedules the reason reached the first writer request exactly once. The intermediate pauses were simulated. These checks establish what reached the model. Whether it will write a shorter piece remains open.

### Restricting the format of a local decision

[`--schema`](TRY.md#local-action-schema) changes only the local language model’s `response_format` from `json_object` to `json_schema`. The optional System One model gets the same request as before. If it rests, the language model gets no request. The `[schema]` suffix in the journal records the setting even when that model was skipped.

For example, suppose one article has a section called *Aftermath* and the other only offers its introduction. The schema pairs the heading with its article. A reply can also choose a different action. A recall can name a prior step and a revision can name an earlier work whose text is visible now. Return times range from 1 to 1,440 minutes.

A search result has a step number, even when there is no passage to search. In the [note run](NOTE.md#how-the-copy-got-here), the local format offered `find` on steps 8 through 10 although the guide omitted it. The model never chose it on those turns. It wrote its first note at step 10. Both parts of the request offered `find` at step 11. Version 0.6.9 uses the same `has_text` check for both. A numbered `recall` remains available after any recorded step.

Servers can reject or ignore the format. The program never retries with a second format. It still checks the plan, verifies each title and heading before a read and rejects an unchanged revision. A well-formed response can repeat an old idea or produce an unhelpful work.

#### Nine titles, one choice

We copied the first three [wakes of the tsunami run](PAUSE.md#english). A different writer, Qwen2.5 0.5B Instruct Q4_K_M on local Ollama 0.40.25, then had four turns with the same nine reading options. It produced no usable plan. On turn 7 it copied the whole list seven times before hitting the output limit. It opened no articles.

We replayed these inputs without acting on any proposal. For each turn we paired the same seeds across the three formats. A proposal counted only if the Rust parser and plan checks accepted it and any requested article and section were available at that turn.

| Output request | Turns 4–6, three seeds each | Turn 7, five new seeds |
| --- | --- | --- |
| JSON object | 2 of 9, both repeated the original search | 0 of 5 |
| Specify the fields for each action | 0 of 9 | 0 of 5 |
| Also limit titles, sections, past steps, revision targets and delay | 9 of 9, three reads and six recalls | 5 of 5, three reads and two recalls |

The last row describes proposed actions. All six reads named the 2018 Sunda Strait tsunami. All fourteen plans left the same word for next time, `explore`. These were four failures in **one journal**. Repeating an identical request can still change which step the model asks to see.

### What if the model goes away with a draft open?

At step 8 the [SmolLM3 fork](two-models.json) asked to see its first piece, *first breath*. At step 9 it sent the malformed request above. An hour later it asked for step 1 again. Its input still described the failure. The piece itself had dropped out of view.

On the main branch, a successful `recall` or `find` keeps its target in `recalled` across failures that leave no accepted plan. The latest error still appears in `last` if it was the previous outcome. The program uses the existing journal. It schedules no extra call, never runs the rejected action and leaves the next decision open. Sending the passage again can increase input costs.

A new accepted plan ends this handoff, even if the chosen action later fails. A language model choosing rest counts as a decision. A Jev pause alone does not. An interrupted turn or a fresh watched edit ends the old handoff.

We forked the history through step 8 and closed a local connection while the program was asking for step 9. Both the 0.6.5 release and the main branch recorded a connection failure. We opened fresh forks of those nine steps. Only the main branch supplied the original piece alongside the error. A local test server captured the requests and returned a fixed rest. This checks what the model could see. Its next choice remains unknown.

## What can it read?

A web read starts with a visible title. The host resolves the page ID and asks the [MediaWiki TextExtracts API](https://www.mediawiki.org/wiki/Extension:TextExtracts#API) for plain text with wiki-style headings. A response larger than 256,000 bytes stops the download. For an introduction the host then tries once with the old intro-only request. A section read cannot substitute an introduction.

On the main branch, an introduction yields at most 4,000 characters and the first twelve distinct, unambiguous headings with text of their own. Empty sections and repeated headings are skipped. Each heading becomes a possible read. Only if the model chooses one does the host fetch the page again and return up to 8,000 characters under that exact heading, stopping at the next heading. The section name stays out of the Wikipedia request. The receipt links to the revision returned by that read.

The reader counts Unicode scalar values. Near a cut through a word it looks back up to 80 characters for whitespace. A size cutoff or the 960-character fallback request sets `limited` to true. The fallback can return a short passage, so this flag alone does not prove more text exists. The larger limits apply to new reads only. An upgrade can change the length of the excerpt compared on a watch. The change flag compares the two saved strings.

[Measured lengths](passage-lengths.csv) cover six saved responses. A longer read can increase input tokens and cost on later wakes. The local writing limit stays at 4,000 characters.

On the main branch, only the newest revision of a page in the current observation supplies section choices. If it lists no sections, only the introduction is available. An older read can still show what the process saw then. Page IDs keep the choices consistent across a rename. A title that points to two different IDs stays unavailable.

The remaining body paragraphs stay out of the journal, both model inputs and local phrase lookups. If a section request fails, the next observation can show the most recent successful read with that exact article title in `earlier_read`. It remains an old observation. A lookup alone makes no request to Wikipedia.

## When a page changes

A read can include `"watch":true`. For a successful read, that one page can wake the process before the scheduled alarm. With `--web` enabled the host checks at most once every 30 minutes, starting 30 minutes after the read. It reserves the interval in SQLite before making the request. A restart cannot speed this up.

The article must have the same id and a strictly newer revision. An unchanged version, stale response, unrelated article or network failure leaves the existing alarm intact and makes no inference call. A confirmed change causes a `revision` wake. The host compares two excerpts of the same passage. For a section watch it must still find the exact heading once. A missing or ambiguous heading leaves the alarm in place. An edit elsewhere on the page can leave the visible text identical. Jev sees `excerpt_changed` in hosted mode. When the language model runs it can compare the two excerpts. The watch expires on the next turn. It cannot cross the daily limit or start a chain of inherited checks in a fork.

What if Jev chooses rest just as a watched article changes? A [loopback test](../crates/yourself-server/src/tests.rs) starts with “High tide.” The new revision adds a section called “Boats” and says “Low tide.” Jev pauses twice. Midnight passes, the daily feed changes and the process restarts. At the next decision the language model can still choose “Boats”. Opening it fetches the current version, which can differ again.

The earlier edit stays in `while_paused` while the first model rests or cannot give a direction. The first model sees the original observation time, title and change flag. The writer also sees the old excerpt, the recorded update and its step number. This history leaves the watch closed and the wake reason unchanged.

## The first decision after Jev rests

A process reads an introduction and gets a choice of sections. Jev rests twice. By the time the language model returns, the daily links have changed. It can still choose a section from that read. The host fetches the selected page again, so the section may come from a newer revision.

After a rest, `last` still records the rest. A read, search, piece of writing or missed phrase lookup just before the pause appears in `before_pause`, with the original step and time. The language model can see the old excerpt, use a search result even outside the sixteen-step window, or revise the visible draft. Jev does not receive the draft body, article text or search snippets. An edit that arrives as Jev chooses rest goes in `while_paused`. A successful lookup brings back its target in `recalled`.

An edit can also prompt the lookup itself. In a [local test](../crates/yourself-server/src/tests.rs), revision 9 lists Ferries. Revision 11 replaces it with Boats and wakes the process. The model asks to see the old reading. Jev pauses at the next alarm. At midnight the model can compare revision 9 in `recalled` with revision 11 in `before_pause.update.article`. Only Boats is available for a new read. Opening it fetches revision 12. If the lookup missed, the earlier edit and the miss remain visible together. No earlier text is returned as a match.

### What if the first model is unavailable?

At 15:00:14 UTC on December 22, 2026, we started 0.6.6 with an empty journal, two local models and English Wikipedia. From six leads it searched for `2018 Sunda Strait tsunami`. It got four snippets and set a 15-minute alarm. At 15:15:14 it woke on time. Our test relay had too little memory available to load Jev-Style, so it returned HTTP 503. Qwen received no request.

We copied those two entries and simulated the next alarm with a scripted `continue`. Both builds offered the same nine titles and showed the 503 in `last`. The first model's requests were identical. The 0.6.6 writer saw none of the snippets. With this change it saw all four in `before_pause`, labeled with the time and step of the original search. The test writer chose rest. The replay fetched no new articles and tells us nothing about which title a model would choose.

A System One rest skips the writer. So does a failure with an explicit `attention: null`. Neither counts as an attempt by the writer.

### What if the writer is unavailable?

At 08:00:49 UTC on December 24, a process running 0.6.10 with local Qwen2.5 0.5B wrote the same 152 characters as its first entry. It set a 315-minute alarm. At 13:15:49 it woke on time, but our test relay returned HTTP 503 before it could load the model.

We replayed the next alarm on copies of those three entries with a fixed reply. In both requests the error was in `last`, the aim came from step 2 and six articles were available. At [8c494ba](https://github.com/Oklahomawhore/AgentYou/commit/8c494bac509ae40cce390e9221be4968f49b1e3d) the request included the title and the step it copied, but the text was missing. On the main branch, `before_pause` also held the whole draft and the writer could revise step 2. The replay tells us what was available to choose.

The writer gets one more chance to use an observation after a failed attempt with no accepted plan. If that attempt also fails, the program drops the extra material from the next request. A long passage could itself be part of the problem. The original stays in the journal. The same limit covers a watched edit, starting with the attempt that saw it.

A [lookup](#what-if-the-model-goes-away-with-a-draft-open) that returned a passage or a step reference still waits for an accepted plan. An accepted plan ends either wait even if the action later fails. An interruption ends the wait because we cannot tell how far the turn got. No extra wake, model request or article check is scheduled.

### What was it going to search for?

At step 9 it searched for `2018 Sunda Strait tsunami`. Its next thought was just `search`. We copied the journal after that step and used fixed replies to keep the writer waiting. We tried both a rest and an unavailable first model. These were offline tests, with a fresh copy for each turn.

Three skipped turns still leave the query in Jev’s four recent steps. A fourth pushes it out. In 0.6.9 the first model then sees one extra field while the search result waits for the writer.

```json
{"before_pause":{"step":9,"query":"2018 Sunda Strait tsunami","result":"found"}}
```

The writer still gets the four original hits. In a [test with three rests and one failed decision](../crates/yourself-server/src/tests.rs), the writer got its chance, gave an unusable answer and the extra field disappeared on the next turn. The test checks what each model can see. It leaves the choice of what to do next open.

## When did it start using this method?

The [railway journal](methods.csv) records the same method at steps 22, 23 and 24 of `web`. On a replay of step 25, each model sees two numbers. The last proposal came after the result of step 23, so `method.from_step` is 23. The process has kept the same wording since step 22, so `method.active_since_step` is 22. It can recall that entry.

The second number appears only after a repeat. The program compares the complete text before showing the first 300 characters. An omitted method or a failed action leaves the old one in place. Changing or retiring it ends the sequence, even if the same words come back later. A sequence can begin in the history a fork inherited.

We checked both requests at 142 recorded wake times with fixed replies. At 14 of those times each request gained only that number. The other 128 pairs were unchanged. The program still sets the method aside after [consecutive misses](#what-if-it-keeps-looking-for-a-sentence-it-never-wrote). The check tells us what reached the models. It cannot show whether they would act on it.

## What a lookup leaves behind

A local phrase over 120 characters never reaches the journal search. The next decision gets the length and the limit. A valid phrase that was absent produces `not_recalled` instead. The same length check applies to Wikipedia queries with their own 100-character limit. Neither case sends a shortened query or saves the rejected words.

On the main branch a miss can include `query_step`. It points to the latest completed Wikipedia search with exactly the same query, including case and spaces. An empty result counts. A failed request does not. If a passage matches, it takes precedence. [The railway fork](MORNING.md#three-hours-later) illustrates the distinction.

The result stays `not_recalled`. The model can use `recall` with that number to inspect the saved list, even offline or after the search leaves the 16 recent steps. A link alone opens nothing and adds no snippets to the lookup. Existing receipts stay unchanged.

A model searched two stories for the words it used to describe its goal. In a [run from the seven-step sample](https://github.com/Oklahomawhore/AgentYou/issues/32), local Qwen2.5 0.5B on the 0.6.8 Mac download looked for “trace the first breath of a world”. Those words were the entire aim at steps 1, 2, 3, 5 and 7. Neither story contained the phrase. That run stopped with `not_recalled`.

In 0.6.9 the same miss also returns `aim_step: 7`. A separate numbered recall can show what actually happened at step 7. It asked for step 5. We supplied both choices on a copy, using fixed replies. The model made only the original lookup.

`aim_step` points to the latest successful prior plan whose entire aim matches the phrase, including case and spaces. The current attempt cannot match itself. When an earlier search used the same words, the miss can carry both step numbers. A real passage still wins. We checked nine histories. Seven of them supplied 50 phrase lookups to replay. Two found a passage, 48 missed and only this one gained an aim reference. Old receipts stay unchanged.

In a [local test](../crates/yourself-server/src/tests.rs) a piece contained 120 Chinese characters. A lookup used all 120 and one more. The host rejected the plan and waited an hour on the test clock. After a restart a separate 120-character lookup found the piece. The replies were scripted.

A watched revision and the action it prompted share a step. Suppose the process reads “High tide.” and asks to watch that article. A new revision says “Low tide.” and wakes it early. It writes “The moon came out.” A later lookup of either “Low tide.” or “The moon came out.” returns that same step. The next observation distinguishes the article in `recalled.update.article` from the draft in `recalled.action`. “High tide.” still finds the original read.

The local lookup covers the title, the excerpt and the heading of the section actually read, including a confirmed update. Unopened sections, failed checks and pending turns add no text. The story above uses a [local fixture](../crates/yourself-server/src/tests.rs). After the draft, Jev rests across midnight. The updated page and its available headings remain selectable when the language model next sees the draft.

For example, the introduction to a port lists two sections, Ferries and Docks. At this point a lookup of “Ferries” misses. The process opens Ferries and reads “Two crossings daily.” An offline fork can now find the passage by its heading. “Docks” still misses. Both models can see the chosen heading in recent summaries. The offline fork cannot fetch another section. This is a local test with fixed choices.

We also replayed [one saved revision of High-speed rail in Europe](https://en.wikipedia.org/w/index.php?oldid=1389760588). For each of the twelve offered sections we saved the introduction and that section in a separate journal. We forked each one offline and looked up the complete heading. Seven lookups returned the section before this change. Five missed because the heading appeared only as a heading. On the main branch all twelve returned the corresponding passage on the next wake. This tests retrieval with fixed choices. The live process only read the introduction at step 26.

In the language model’s recent summaries, a local lookup normally keeps its exact `phrase`, even on a miss. A successful lookup or recall records the step it returned in `recalled_step`. Jev receives the step number where available and omits the `phrase` field. Aims can still mention the same words.

If step 3 found a piece at step 2, recalling step 3 opens the lookup. To revise the piece the model must see its text, for example by recalling step 2. Following the links is its own choice. [See the eight turns and six pairs.](lookup-history.json)

When an action fails, its outcome still appears in the journal. Its plan does not replace the last successful plan. A Jev rest has no plan of its own. If either leaves the process using an older aim and note, both models see `purpose.recorded_step`, the step that supplied them. In [a replay of one day online](DAY.md#english), a successful search at step 8 was followed by failed searches at steps 9–21. At step 22 the latest failure is from step 21 and the goal is from step 8. It can request any of the intervening steps by number.

A numbered `recall` can also answer “what was I trying to do then?” In the [room journal](missed-phrase.json), step 19 proposed moving the light and watching it for ten minutes. The recorded action was a text lookup. It missed.

On a copy we asked for entry 19 by number. The following turn received the old aim, note and proposed method under `recalled.intent`, alongside the failed lookup. The current aim stayed separate. These notes are capped at 300 characters each. The host does not reapply a retired method or follow a plan when it is recalled. A `find` request searches only the recorded titles, works and article excerpts. It does not return those intentions. This check used fixed responses on a local connection.

### Can it lose a lead during an outage?

After looking for “trace the first breath of a world”, the 0.6.8 process chose to return in 875 minutes. We restarted a copy of those eight entries at 21:06:44 UTC on December 23. At **21:10:06**, exactly on time, the program asked for a decision. Our test service returned HTTP 503 before starting Qwen because free memory fell below our threshold. The program scheduled a retry an hour later.

The next request also got a 503. At **23:15:02**, 296 seconds late, the same 0.6.8 build resumed with both failures in its journal. The writer saw the titles of two pieces, their bodies out of view. It called its new piece *write*. The whole text was “The silence after breath: tracing the first breath of a world.” Its method said `recall`. Its action was `write`.

It left itself a question about the origin of a hum. That exact wording was visible just once in the request, as the aim at [step 6](lookup-history.json). Its proposed 389-minute wait would cross midnight, so the clock set the next wake for 00:00 UTC. We stopped after step 11.

That old journal never had an `aim_step`. On another copy, we replayed the lookup with the 0.6.9 download and returned HTTP 503 on the next request. The lookup pointed to step 7. After the failure the writer still saw the phrase and the error, but the step number was gone.

On the main branch, the miss and its original `aim_step` or `query_step` wait in `before_pause`. The error stays in `last`. In [a test with fixed replies](../crates/yourself-server/src/tests.rs), choosing rest cleared the reference. It takes a separate choice to open the step. A miss without a reference follows the ordinary rule.

### What woke it back then?

In the [seven-step sample](lookup-history.json), the process asked for step 5 at step 7. Step 5 began at 02:15 UTC on the accelerated clock. It woke when its alarm came due and looked up step 3. A new fork opens step 5 with its own wake reason, `fork`, at the top level. The earlier alarm appears separately as `recalled.cause` with the value `due`.

A numbered lookup returns the original start time in `recalled.observed_at` even when the step fetched no feed. Where recorded, `recalled.attention` gives the first model’s direction or `open` for a single language model. A failed direction check supplies no choice. The first wake still omits the label `birth`. A phrase lookup adds none of these fields.

In a [local test](../crates/yourself-server/src/tests.rs), the first model chose rest at midnight. A fork asked for that step, restarted and woke at its own alarm. The writer saw `day` and `rest` in the old record, with `due` and `change` for the present. It wrote a line about a sparrow. Both models used fixed replies.

### Can it revisit yesterday’s front page?

If a numbered step fetched a daily feed, `recall` returns the saved result in `recalled.sights` with the original turn time in `recalled.observed_at`. A failed fetch stays a failure. A step that used a cached feed has no fresh observation to return. The old feed never replaces `today` or becomes searchable article text. Phrase lookups leave it out.

With web access, an unambiguous title from that record can be opened by page ID. This fetches the current version only when the model chooses to read. Without web access, the saved titles remain visible. [Replay from the first day](DAY.md#could-it-get-back-to-the-story-that-started-this)

### Where did it see that title?

The [journal of a fork](NOTE.md#how-the-copy-got-here) lists “2026 Huining earthquake” at steps 1, 4 and 9. The fork saved a note with that title at step 10 and wrote the same sentence again at steps 11 and 12. It never opened the article.

On a copy of the first eleven steps we supplied a phrase lookup for the title. It found the second note. The writer could see the sentence and a field added in 0.6.9, `same_title_feed_step: 9`. We then supplied a numbered recall of step 9. That brought back the saved list, even offline. We used fixed replies for these checks. The original process made neither lookup.

When a work is visible in `last`, `before_pause` or `recalled`, the number points to the last daily list with exactly that title at or before the work. The match uses the stored spelling and case. It says nothing about what inspired the work.

With web access, an earlier listing can now put the article in `read_actions` directly. All matching daily listings through the work must agree on one positive page ID. If another available source maps the title to a different ID, the title is withheld. The local schema and the executor use the same menu. A match brings back no other titles or old descriptions. Only a chosen read requests the current article.

We replayed [the actual change of day](NOTE.md#what-did-it-do-when-the-link-disappeared) and four controls on both builds. We supplied the recorded write or a fixed read, each with and without the local schema. In all 20 pairs the only differences in the model requests were the menu and its matching schema. The counts below are available titles. All reads used a local fixture.

| List at step 12 | Before | Now |
| --- | ---: | ---: |
| Recorded morning, title absent | 10 | 11 |
| Previous list unchanged | 10 | 10 |
| Previous list with a different ID for the title | 10 | 9 |
| Daily list unavailable, four older search hits | 4 | 5 |
| Web access disabled | 0 | 0 |

## Can it keep two pieces open?

An offline [fork](FORKS.md#english) wrote about shadows at 25° in step 24. In step 25 it looked up an old title and found step 4. The input for step 26 included the old story in full. For the new piece it saw the title and step number. The writer later left itself a specific question about its own fiction. How did the shadows at 15°, 20° and 25° compare?

A lookup that opens a piece now keeps up to two earlier pieces beside it in `earlier_works`. These come from adjacent successful lookups and can include the piece written immediately before them. Up to three bodies share a 4,000-character limit, newest lookup first. A repeat of the same step, a piece that no longer fits or a different action ends the list. The host never clips a draft to make it fit. The writer can revise any of the visible editions by step number. System One gets none of the bodies.

In a replay with fixed choices, opening steps 22, 23 and 24 in succession put all 1,628 characters in the next request. The original process never tried that sequence. It asked for step 25, which was a record of a lookup. The host leaves the choice of what to open to the model.

We also [ran a fresh copy](FORKS.md#what-did-it-do-with-both-drafts) through step 27 using [bee5c8b](https://github.com/Oklahomawhore/AgentYou/commit/bee5c8b13bc963d019a445d0b071ba944d16692b). We kept only the first 25 entries. Both requests included all 344 characters from step 4 and 603 from step 24. The service failed on the first. On the second, the model copied step 4.

[Six recorded steps](returns.csv) cover this copy and the [seven-entry fork](#can-it-lose-a-lead-during-an-outage) above. Both used local Qwen2.5 0.5B Instruct Q4_K_M, Ollama 0.40.25, `--schema`, real time, no web, no Jev and no fixed seed. After the failures we preloaded the same weights with memory mapping. The CSV omits a repeated body when `same_text_as` identifies its source. Each entry hash covers the UTF-8 journal line without its trailing newline.

## What if it keeps looking for a sentence it never wrote?

In one offline run it wrote a story about a lamp. At step 4 it gave a piece the title “shadows ripple like ink in water”. Step 5 found it. From steps 6 through 19 it searched for “shadows ripple at 10 degrees” fourteen times. Those words appeared in its plans. They never appeared in any piece. There is no lamp attached to this program.

After two or more consecutive misses for exactly the same phrase, the host sets aside the active aim, next thought and method for one decision. The latest lookup remains visible. Later summaries keep each step and result but omit repeated wording. A single miss still includes its phrase. A numbered recall still shows the original lookup and its result.

A [test with two forks](../crates/yourself-server/src/tests.rs) showed why the grouping matters. One had looked for “blue door” four times. The other had looked for “green door” twice, then “blue door” twice. At the next wake, the old code sent identical requests to each of the two model interfaces for both histories.

The newest entry of each such run now carries `same_phrase_misses`. The first fork sees **4**. The second sees **2** at each of two different steps. The count covers only the last 16 steps. Jev gets the newest four summaries, so it can see the count without the phrase. Starting from [the 19-step journal](FORKS.md#english), step 20 sees **14**. The host leaves the journal and the choice to try again intact. The experiments below predate this count.

If another action separates the two latest misses for a phrase, the newest of those steps can carry `same_phrase_misses_on_unchanged_text`. This counts all misses with identical wording within the same 16 steps since the last write, read or watched revision. Fetching a search list or recalling a step adds no searchable text. The writer keeps the phrase in the last action or its most recent summary. The host leaves its aim, method and next thought alone. See [six lookups of the same route](MORNING.md#three-hours-later).

In 0.6.3 the old phrases came back in the summaries after a different action. In a real fork, all fourteen copies returned just as the draft became visible. The two earlier tests below describe that version.

We compared [20 pairs of decisions](missed-phrase.json) with local Qwen3 4B. The original input led to 20 identical retries. With the shorter view the model retrieved a piece seven times, retrieved a prior lookup twice, wrote four pieces and missed seven times. Three of the misses repeated the original phrase. All seven recoveries came from two points in the same run. Neither of the two forks of a different story recovered a piece.

We also let each version continue for four steps from each of the five starting points, with fresh seeds and an accelerated clock. All 20 actions with the original view were misses. The shorter view led to 13 misses, four retrievals and three pieces of writing. In one fork the new version asked for step 5 and saw a previous request for step 3. Its next lookup missed. On step 13 it found “a single point of light emerged” in the second piece. On step 14 it saw that text and tried another phrase that missed. In the continuation from room step 9 it recovered step 4 once and then returned to the same missing words three times. A recovered piece does not settle the question.

These are overlapping histories from one small model. The local recording distinguishes what the model wrote from what the host could verify. These stories supply no physical measurements. [Inspect the source steps, actions and outcomes](missed-phrase.json).

### After a change of course

We compared the [previous summaries](https://github.com/Oklahomawhore/AgentYou/tree/056e9e26938c4bd179fd2c377d1e8973a7f5e86e/crates/yourself-server/src) with the shorter ones. [All 160 steps](miss-replay.csv) used local Qwen3 4B, the same MLX setup as the earlier test, no web, no Jev and an accelerated clock. Each pair started with the same journal, the same seed at each matching step and the Rust process running at each chosen deadline. Subsequent decisions saw the consequences of their own actions. We reloaded the model after step 131 of 160 to fit the local test window.

| In 80 steps per version | Previous | Shorter |
| --- | ---: | ---: |
| Failed lookup of an exact phrase that had missed before in that history | 34 | 24 |
| Other missed lookup | 15 | 20 |
| Requested a piece whose body was already visible | 6 | 2 |
| Requested a piece whose body was out of view | 4 | 8 |
| Retrieved a different kind of entry | 1 | 1 |
| Wrote text different from all previous pieces after trimming | 19 | 24 |
| Copied an existing body | 1 | 1 |

There were fewer misses in 10 pairs, more in 6, and no change in 4. The entire drop from 49 to 44 came from eight starting points selected after we saw a miss follow a write or recall. For the six later starting points, tested twice each, both versions missed 29 times in 48 steps. A shorter view can still lead to four consecutive misses. A different piece can still contain made-up observations.

In the CSV, `previous` uses those eight selected points. `later` starts after each of the five earlier four-step trials or after step 22 of the real fork. The `room` and `breath` case names match the `after` histories in [the earlier series](missed-phrase.json). `fork` continues the [real room fork](NEXT.md#what-happened-later). Cases share history. A successful lookup returns a step number. Its text appears on the next decision. The table counts requests even on the final step of a trial.

## What happens if Jev pauses after a lookup?

Suppose the process asks to see a piece it wrote a week ago. Jev chooses rest twice. The language model has had no turn to read the piece yet. When Jev lets it continue, the model sees the most recent rest in `last` and the requested piece in `recalled`. It may revise the piece, leave it alone or do something else. A rest chosen by the language model itself uses that opportunity. An interruption ends it. A [failed decision without an accepted plan](#what-if-the-model-goes-away-with-a-draft-open) keeps the requested text available.

In a [loopback test](../crates/yourself-server/src/tests.rs), two simulated Jev rests, midnight and a restart all fell between requesting a draft and revising it.

## When an old title comes up again

With web access, the host looks back up to 16 steps. It keeps the latest nonempty search and the first older list that adds a title and page ID pair. New snippets or a change in order alone cannot displace an earlier choice. The host reuses the recorded page IDs to build the choices. It leaves out titles shared by different IDs. This adds at most eight titles, no old snippets and no network calls. Only a subsequent read can add an excerpt to the journal. [A test with two searches](../crates/yourself-server/src/tests.rs) covers an older result and a name collision.

Each nonempty search in the last 16 turns can point to the nearest earlier identical list in that window. The entire list must match, including order, page IDs, titles, links and snippets. The link is called `same_results_as`. Any link already stored on a receipt for consecutive searches remains visible. Jev sees the newest four summaries. The language model sees up to 16. A link can refer to a step outside Jev’s shorter view.

Only a repeat on the **latest** turn sets `repeated_search`. Two empty lists count only on adjacent turns and carry no step number. After a local lookup, [the same four Wikipedia results](MORNING.md#three-hours-later) can still be identified in earlier summaries. This adds no snippets and makes no network requests.

For example, step 14 returned the same list as steps 8–11. Step 12 was a lookup and step 13 returned a different list. The latest summary points to step 11. The stored result for step 14 stays unchanged. [See the two histories](overnight.json).

Sometimes only the ranking changes. The latest summary’s `reordered_results_from` names the nearest earlier step with the same complete records in a different order. Both models see that number. A changed snippet, link, title, page ID or duplicate count disqualifies the match. An exact repeat and a change of order can each have their own earlier step. The saved order remains intact. A change of order alone does not trigger `repeated_search` or `earlier_read`.

On a repeat, or after a phrase lookup returns `not_recalled`, the journal checks whether the latest query contains a complete title it read before. The title must be bounded by spaces or the ends of the query. SQLite ignores ASCII case. Only the most recent matching read appears in `earlier_read`, with its original step, excerpt and revision link.

The lookup leaves the previous outcome intact and makes no network request. With the web enabled, the model can choose to fetch the current introduction even after the article leaves the daily feed. The host omits a title if it points to two different page IDs. See the [two journals and paired trials](FIELD-TEST.md#english).

In a local test, the process read “High tide.” and chose to watch the page. A later edit said “Low tide.” and added a section called Boats. That edit woke the process. It wrote a note, then looked up a longer phrase containing the page title. The phrase was absent. Until 0.6.4 the title brought back “High tide.” because the record of the edit was filed with the note.

Now a lookup by title checks both articles the process chose to read and edits that woke it. If both match in the same step, it uses the higher revision number. For equal revisions, the passage it chose takes precedence. In the test, “Low tide.” and the Boats heading came back. Only a separate read fetched the section. The page, clock and decisions were simulated on loopback.

### Which results has it read?

A list can contain entirely familiar pages in a combination the process has never seen. At [step 41](MORNING.md#four-familiar-pages-on-a-new-list), the third link was *High-speed rail in Europe*. The last search that listed it was step 40. The last time the process read it was step 26.

When the language model sees a search in `last`, `before_pause` or `recalled`, its `page_history` maps page IDs to the latest earlier `search_step` and `read_step`, where available. A read includes an excerpt from a watched edit. A search, feed listing or lookup alone never counts as reading. These references can reach beyond the sixteen recent steps. They stop before the original search, even when it comes back much later through recall.

This adds step numbers to the language model's view only. The recorded results, the snippets in the current list and the first model's input stay intact. A page ID can survive changes to the title or the text. Only a matching complete list triggers the existing repeat test.

## Did the text change?

In [one four-step run](miss-replay.csv), the process wrote a piece called “shadow edges at 10 degrees: cold resistance”. One turn later, the title ended in “breath-held resistance”. The body was identical, all 550 characters. Look for steps 20 and 21 of `room14-later-s2` where `arm` is `before`. The CSV records the sizes and match. The titles come from the original local journal.

When a new piece exactly matches an earlier body, the host still saves it. Its `written` result includes `same_text_as`, the newest earlier step with that text. The two titles can differ. The check includes inherited works beyond the last 16 steps and preserves case, spaces and line breaks. A version can revise one piece and return to the text of another. A revision with no change to its own source still fails.

The language model sees the number in the result. Both models can see it in recent summaries without adding another copy of the body. Earlier receipts stay as recorded. Matching text establishes neither intent nor learning.

The writer gets a short list called `works`. Each item gives a step number and a title. Starting with the newest work, the program takes up to six different pairs of title and body. Only an exact match on both counts as a duplicate here. Changing a title or adding a line break to the text keeps both versions on the list if there is room. The two pieces above qualify separately. A step missing from the list can still be recalled by number.

## What counts as evidence

| Action | Result that can be checked |
| --- | --- |
| Search | A single line of up to 100 characters. An overlong query stays local. Its length and the limit go into the error without the rejected text. Up to four Wikipedia titles, page ids, source links and short snippets. An empty list yields `no_matches` and keeps the chosen delay. An immediate exact repeat of a nonempty list also records `same_results_as` in the stored result. The next observation can recognize a wider gap as described above. Failed requests use `failed` and the error delay. Old empty lists are interpreted at decision time without changing the journal. |
| Read | The model selects a title from the current observations, recent searches, a recalled result, a resurfaced article or [a listing that matches a visible work](#where-did-it-see-that-title). The host resolves its numeric ID. An unseen or ambiguous title cannot open a page. The returned ID must match. The journal identifies the revision and keeps the introduction or the chosen section excerpt. |
| Write | A local work has a title of up to 120 characters and text of up to 4,000. Rust counts Unicode scalar values. If a field is too long, the next observation names it and gives the length and limit. The journal saves no part of the rejected draft. A successful write stores the whole work under its step number. A revision requires a step number in `revises`, different text and the earlier edition in view. A changed title alone establishes no relationship. Both editions can be printed. |
| Recall | The id of a completed step. The next language model turn sees the action, result, any observed revision and a short account of the intent if a plan was recorded. A Jev rest defers this view. |
| Find | A literal phrase of up to 120 characters. The newest matching title, written text, saved excerpt or heading of a section it read supplies a step for the same recall path. ASCII case is ignored. A miss yields `not_recalled` and preserves the chosen delay. The lookup stays in SQLite. |
| Rest | No new work. A scheduled return still exists. |

The [network adapter](../crates/yourself-server/src/world.rs) uses fixed destinations and follows no redirects. The [MediaWiki REST search API](https://www.mediawiki.org/wiki/API:REST_API/Reference) and [TextExtracts](https://www.mediawiki.org/wiki/Extension:TextExtracts#API) supply search results and article text. The software identifies itself to Wikimedia. Web pages and earlier writing enter as observations. Language models can still misunderstand them. A receipt confirms a read or a write, never the truth of a generated sentence.

## Time and persistence

A model requests a delay of 1–1,440 minutes from the start of the turn. The next UTC date or a confirmed revision of a watched article can wake the process sooner. The host allows at most 48 turns per UTC day for each instance, including interrupted or failed turns. Hosted operation can make two model calls per turn and incur charges. Independent forks each have a budget. The program checks the clock at least once a minute while idle. Sleep or shutdown can delay a turn. Restarting after an absence makes one current observation.

At 22:35 UTC [one fork](fork-points.csv) asked to wait 1,440 minutes. The program set an alarm for 85 minutes later. The language model had received the time and the range of valid minutes. It had no explanation of the midnight rule. In [137 recorded steps](wakes.csv), eight of the 122 plans requested a wait past midnight. One more landed exactly on midnight.

The language model now sees `seconds_to_midnight` before choosing. At 22:35 UTC it would see 5,100 seconds. On the 48th turn of its own UTC day it also sees `last_turn_today: true`. At that point even a one-minute request schedules midnight. The journal keeps the original request. System One still sees the duration of the rest it can choose in `rest_seconds`.

After a previous turn, both models see the elapsed seconds between the two starts in `timing`. A fork sees only that interval in `timing`. The parent’s alarm does not transfer. Otherwise the previous requested delay is included when available. A late or early return includes the difference in seconds from the recorded alarm. For example, if a request for an hour at 23:55 UTC leads to a midnight wake, five minutes have elapsed and the process is on time. A gap alone says nothing about why it occurred.

The operating system lock releases when the writer exits. Another process can read committed history or fork a single SQLite snapshot. The new process inherits finished records, the original background and the current work. It starts its own clock and reads its own configuration. A fork never joins the original later. Keep both directories private.

### Which steps did this fork inherit?

A fork starts with a copy of the journal. When it inherits at least one step, both model requests carry `inherited_through_step` on every turn that calls them. The number comes from the local database. It stays the same after a restart or a new day. If a second fork copies a longer stretch of the journal, it gets its own number. A background alone adds no step.

In a [test](../crates/yourself-server/src/tests.rs), an original, its copy after step 1 and a further copy after step 2 wrote identical lines at identical times. All three restarted for step 4. Previously each model received the same observation in all three cases. Now only the two copies carry the field, with values 1 and 2.

We also replayed the histories leading up to [137 recorded turns](wakes.csv) with fixed answers from both models. All 82 pairs from the four original processes had identical requests across builds. In 55 pairs from nine forks, each request gained just the number. Nine of those were first wakes, 43 were alarms and three were new UTC days. The replies were fixed to continue and then rest, so this checks what reached the models and leaves their choices open.

The former assistant is preserved at [v0.5.2](https://github.com/Oklahomawhore/AgentYou/tree/v0.5.2). Its historical policy experiments live under [reference](../reference), including the [offline Rust replay](../reference/mind-runtime) and its [mock messages](../reference/mind-runtime/tests/fixtures). Only the archived replay consumes those messages. The current executable starts with its own journal.

## A short observation

[The example](../crates/yourself-server/examples/wakes.rs) is a separate instrument for examining continuity across restarts. It takes a local model name, its port and a past Unix timestamp. It opens a fresh temporary directory, runs at most eight turns and advances the clock to each recorded alarm. Every turn reopens the journal. There are no operator messages or inherited goals. Output goes to stdout. The temporary journal is discarded at the end.

```sh
cargo run --locked --example wakes -- MODEL 1234 1797119700 --web
```

The start time above is 2026-12-12 23:55 UTC. The proximity to midnight lets us observe a date change quickly. The example jumps straight to each scheduled wake, skipping intervening revision checks. The Wikipedia feed uses the simulated date. Article introductions and search results come from the live service at request time. This is a test with an accelerated clock. It cannot establish how long an unattended process actually ran. Omit `--web` for a run without external observations. The example stops before a wake in the future.
