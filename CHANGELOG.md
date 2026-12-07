## [0.4.2](https://github.com/terror/kotomori/releases/tag/0.4.2) - 2026-12-06

### Added

- Allow command tool calls to set a timeout ([#407](https://github.com/terror/kotomori/pull/407) by [terror](https://github.com/terror))

### Fixed

- Show device code sign-in prompts in transcript ([#424](https://github.com/terror/kotomori/pull/424) by [terror](https://github.com/terror))
- Stop redrawing while idle ([#413](https://github.com/terror/kotomori/pull/413) by [terror](https://github.com/terror))
- Skip /fork without messages ([#412](https://github.com/terror/kotomori/pull/412) by [terror](https://github.com/terror))
- Advance queued inputs after Ctrl-C interrupt ([#411](https://github.com/terror/kotomori/pull/411) by [terror](https://github.com/terror))
- Start new session on /clear ([#410](https://github.com/terror/kotomori/pull/410) by [terror](https://github.com/terror))
- Send path prompts to agent and keep unrecognized commands ([#409](https://github.com/terror/kotomori/pull/409) by [terror](https://github.com/terror))
- Quit session on terminal read error ([#408](https://github.com/terror/kotomori/pull/408) by [terror](https://github.com/terror))
- Return tool decode errors to the model ([#405](https://github.com/terror/kotomori/pull/405) by [terror](https://github.com/terror))

### Misc

- Fix `map_unwrap_or` lint ([#406](https://github.com/terror/kotomori/pull/406) by [terror](https://github.com/terror))
- Inline `Message::agent helper` ([#364](https://github.com/terror/kotomori/pull/364) by [terror](https://github.com/terror))
- Consolidate agent protocol tests ([#357](https://github.com/terror/kotomori/pull/357) by [terror](https://github.com/terror))
- Flatten integration test directory ([#363](https://github.com/terror/kotomori/pull/363) by [terror](https://github.com/terror))
- Consolidate `DurationExt` unit tests ([#360](https://github.com/terror/kotomori/pull/360) by [terror](https://github.com/terror))
- Consolidate `Frame` unit tests ([#361](https://github.com/terror/kotomori/pull/361) by [terror](https://github.com/terror))
- Consolidate `StrExt` unit tests ([#362](https://github.com/terror/kotomori/pull/362) by [terror](https://github.com/terror))
- Port malformed tool call atomicity test ([#350](https://github.com/terror/kotomori/pull/350) by [terror](https://github.com/terror))
- Remove trivial adapter tests ([#353](https://github.com/terror/kotomori/pull/353) by [terror](https://github.com/terror))
- Remove redundant unit tests ([#346](https://github.com/terror/kotomori/pull/346) by [terror](https://github.com/terror))
- Split integration tests into themed modules ([#345](https://github.com/terror/kotomori/pull/345) by [terror](https://github.com/terror))
- Fold `ToolOutputComponent` into `ToolInvocationComponent` ([#344](https://github.com/terror/kotomori/pull/344) by [terror](https://github.com/terror))
- Rename `TranscriptErrorComponent` to `ErrorComponent` ([#343](https://github.com/terror/kotomori/pull/343) by [terror](https://github.com/terror))
- Rename `TranscriptToolInvocationComponent` to `ToolInvocationComponent` ([#342](https://github.com/terror/kotomori/pull/342) by [terror](https://github.com/terror))
- Rename `OutputPreviewComponent` to `ToolOutputComponent` ([#341](https://github.com/terror/kotomori/pull/341) by [terror](https://github.com/terror))
- Simplify composer rendering ([#340](https://github.com/terror/kotomori/pull/340) by [terror](https://github.com/terror))
- Extract reusable list selection and viewport behavior ([#339](https://github.com/terror/kotomori/pull/339) by [terror](https://github.com/terror))
- Add component composition helpers ([#338](https://github.com/terror/kotomori/pull/338) by [terror](https://github.com/terror))
- Lay out components once at the final content width ([#337](https://github.com/terror/kotomori/pull/337) by [terror](https://github.com/terror))
- Simplify agent tests ([#336](https://github.com/terror/kotomori/pull/336) by [terror](https://github.com/terror))

## [0.4.1](https://github.com/terror/kotomori/releases/tag/0.4.1) - 2026-10-14

### Added

- Add `r` alias for `resume` ([#320](https://github.com/terror/kotomori/pull/320) by [terror](https://github.com/terror))

### Misc

- Borrow request inputs until provider conversion ([#334](https://github.com/terror/kotomori/pull/334) by [terror](https://github.com/terror))
- Simplify `Transcript` surface area ([#333](https://github.com/terror/kotomori/pull/333) by [terror](https://github.com/terror))
- Remove unit tests covered by integration tests ([#330](https://github.com/terror/kotomori/pull/330) by [terror](https://github.com/terror))
- Port corrupt transcript test to integration ([#329](https://github.com/terror/kotomori/pull/329) by [terror](https://github.com/terror))
- Port database migration test to integration ([#328](https://github.com/terror/kotomori/pull/328) by [terror](https://github.com/terror))
- Port tool output preview test to integration ([#326](https://github.com/terror/kotomori/pull/326) by [terror](https://github.com/terror))
- Extract tool result predicate into `Message` helper ([#325](https://github.com/terror/kotomori/pull/325) by [terror](https://github.com/terror))
- Port transcript wrapping tests to integration ([#324](https://github.com/terror/kotomori/pull/324) by [terror](https://github.com/terror))
- Port approval escaping test to integration ([#323](https://github.com/terror/kotomori/pull/323) by [terror](https://github.com/terror))
- Port unknown tool error test to integration ([#322](https://github.com/terror/kotomori/pull/322) by [terror](https://github.com/terror))
- Simplify agent instruction loading ([#321](https://github.com/terror/kotomori/pull/321) by [terror](https://github.com/terror))
- Share directory formatting between production and tests ([#319](https://github.com/terror/kotomori/pull/319) by [terror](https://github.com/terror))

## [0.4.0](https://github.com/terror/kotomori/releases/tag/0.4.0) - 2026-10-10

### Added

- Add `fork` command ([#302](https://github.com/terror/kotomori/pull/302) by [terror](https://github.com/terror))
- Add `copy` command ([#299](https://github.com/terror/kotomori/pull/299) by [terror](https://github.com/terror))
- Add `rename` command ([#296](https://github.com/terror/kotomori/pull/296) by [terror](https://github.com/terror))

### Fixed

- Recover pending tool calls when resuming sessions ([#315](https://github.com/terror/kotomori/pull/315) by [terror](https://github.com/terror))
- Handle bracketed paste as a single edit ([#289](https://github.com/terror/kotomori/pull/289) by [terror](https://github.com/terror))
- Preserve whitespace in submitted prompts ([#288](https://github.com/terror/kotomori/pull/288) by [terror](https://github.com/terror))

### Misc

- Extract tool result predicate into `UserMessageContent` helper ([#317](https://github.com/terror/kotomori/pull/317) by [terror](https://github.com/terror))
- Extract agent entry predicate into `TranscriptEntry` helper ([#316](https://github.com/terror/kotomori/pull/316) by [terror](https://github.com/terror))
- Port tool entry spacing test to integration ([#310](https://github.com/terror/kotomori/pull/310) by [terror](https://github.com/terror))
- Port draft reasoning tests to integration ([#311](https://github.com/terror/kotomori/pull/311) by [terror](https://github.com/terror))
- Port failed tool rendering test to integration ([#314](https://github.com/terror/kotomori/pull/314) by [terror](https://github.com/terror))
- Port database schema error test to integration ([#313](https://github.com/terror/kotomori/pull/313) by [terror](https://github.com/terror))
- Port command screen tests to integration ([#312](https://github.com/terror/kotomori/pull/312) by [terror](https://github.com/terror))
- Port queued input rendering test to integration ([#309](https://github.com/terror/kotomori/pull/309) by [terror](https://github.com/terror))
- Port model argument tests to integration ([#308](https://github.com/terror/kotomori/pull/308) by [terror](https://github.com/terror))
- Port reasoning spacing test to integration ([#304](https://github.com/terror/kotomori/pull/304) by [terror](https://github.com/terror))
- Port error rendering tests to integration ([#306](https://github.com/terror/kotomori/pull/306) by [terror](https://github.com/terror))
- Port startup screen tests to integration ([#305](https://github.com/terror/kotomori/pull/305) by [terror](https://github.com/terror))
- Port empty reasoning test to integration ([#303](https://github.com/terror/kotomori/pull/303) by [terror](https://github.com/terror))
- Port reasoning content test to integration ([#301](https://github.com/terror/kotomori/pull/301) by [terror](https://github.com/terror))
- Wrap system prompt to 80 columns ([#300](https://github.com/terror/kotomori/pull/300) by [terror](https://github.com/terror))
- Port reasoning toggle test to integration ([#298](https://github.com/terror/kotomori/pull/298) by [terror](https://github.com/terror))
- Port approval interruption test to integration ([#297](https://github.com/terror/kotomori/pull/297) by [terror](https://github.com/terror))
- Extract composer history ([#295](https://github.com/terror/kotomori/pull/295) by [terror](https://github.com/terror))
- Port unknown command test to integration ([#294](https://github.com/terror/kotomori/pull/294) by [terror](https://github.com/terror))
- Port command submission variants to integration ([#293](https://github.com/terror/kotomori/pull/293) by [terror](https://github.com/terror))
- Port streaming clear test to integration ([#292](https://github.com/terror/kotomori/pull/292) by [terror](https://github.com/terror))
- Use `key` for integration test input ([#291](https://github.com/terror/kotomori/pull/291) by [terror](https://github.com/terror))
- Port streaming quit test to integration ([#290](https://github.com/terror/kotomori/pull/290) by [terror](https://github.com/terror))
- Port multiline input tests to integration ([#287](https://github.com/terror/kotomori/pull/287) by [terror](https://github.com/terror))
- Port immediate submission tests to integration ([#286](https://github.com/terror/kotomori/pull/286) by [terror](https://github.com/terror))
- Port queue interruption test to integration ([#285](https://github.com/terror/kotomori/pull/285) by [terror](https://github.com/terror))
- Port queue tests to integration ([#284](https://github.com/terror/kotomori/pull/284) by [terror](https://github.com/terror))
- Port interruption tests to integration ([#283](https://github.com/terror/kotomori/pull/283) by [terror](https://github.com/terror))
- Port command completion test to integration ([#282](https://github.com/terror/kotomori/pull/282) by [terror](https://github.com/terror))
- Port clear command tests to integration ([#281](https://github.com/terror/kotomori/pull/281) by [terror](https://github.com/terror))
- Port remaining prompt history tests to integration ([#280](https://github.com/terror/kotomori/pull/280) by [terror](https://github.com/terror))
- Simplify integration screen expectations ([#279](https://github.com/terror/kotomori/pull/279) by [terror](https://github.com/terror))
- Port prompt history tests to integration ([#278](https://github.com/terror/kotomori/pull/278) by [terror](https://github.com/terror))
- Port approval tests to integration ([#277](https://github.com/terror/kotomori/pull/277) by [terror](https://github.com/terror))
- Consolidate config override tests ([#276](https://github.com/terror/kotomori/pull/276) by [terror](https://github.com/terror))
- Simplify config loading and rename parsing test ([#275](https://github.com/terror/kotomori/pull/275) by [terror](https://github.com/terror))

## [0.3.1](https://github.com/terror/kotomori/releases/tag/0.3.1) - 2026-10-08

### Fixed

- Remove tool call and round caps ([#259](https://github.com/terror/kotomori/pull/259) by [terror](https://github.com/terror))
- Fix static ARM release builds ([#258](https://github.com/terror/kotomori/pull/258) by [terror](https://github.com/terror))

### Misc

- Port missing config test to integration ([#273](https://github.com/terror/kotomori/pull/273) by [terror](https://github.com/terror))
- Port startup error tests to integration ([#272](https://github.com/terror/kotomori/pull/272) by [terror](https://github.com/terror))
- Port idle quit tests to integration ([#271](https://github.com/terror/kotomori/pull/271) by [terror](https://github.com/terror))
- Add declarative test input helpers and validation ([#270](https://github.com/terror/kotomori/pull/270) by [terror](https://github.com/terror))
- Remove redundant `ResumePicker` test ([#269](https://github.com/terror/kotomori/pull/269) by [terror](https://github.com/terror))
- Remove redundant `State` test ([#268](https://github.com/terror/kotomori/pull/268) by [terror](https://github.com/terror))
- Remove redundant `LineComponent` tests ([#267](https://github.com/terror/kotomori/pull/267) by [terror](https://github.com/terror))
- Remove redundant `TranscriptComponent` tests ([#266](https://github.com/terror/kotomori/pull/266) by [terror](https://github.com/terror))
- Remove redundant `Run` test ([#265](https://github.com/terror/kotomori/pull/265) by [terror](https://github.com/terror))
- Remove redundant `Message` test ([#264](https://github.com/terror/kotomori/pull/264) by [terror](https://github.com/terror))
- Remove redundant `Settings` test ([#263](https://github.com/terror/kotomori/pull/263) by [terror](https://github.com/terror))
- Remove redundant `Renderer` tests ([#262](https://github.com/terror/kotomori/pull/262) by [terror](https://github.com/terror))
- Remove redundant `RenderPlan` tests ([#261](https://github.com/terror/kotomori/pull/261) by [terror](https://github.com/terror))
- Remove redundant `WriteExt` tests ([#260](https://github.com/terror/kotomori/pull/260) by [terror](https://github.com/terror))

## [0.3.0](https://github.com/terror/kotomori/releases/tag/0.3.0) - 2026-10-07

### Added

- Collapse thinking traces by default ([#242](https://github.com/terror/kotomori/pull/242) by [terror](https://github.com/terror))
- Add support for markdown rendering ([#237](https://github.com/terror/kotomori/pull/237) by [terror](https://github.com/terror))
- Add support for queued steering ([#201](https://github.com/terror/kotomori/pull/201) by [terror](https://github.com/terror))

### Fixed

- Complete interrupted tool calls during transcript finalization ([#256](https://github.com/terror/kotomori/pull/256) by [terror](https://github.com/terror))
- Keep resume picker controls and selection visible ([#239](https://github.com/terror/kotomori/pull/239) by [terror](https://github.com/terror))
- Kill command descendants on cancellation ([#238](https://github.com/terror/kotomori/pull/238) by [terror](https://github.com/terror))
- Preserve streamed provider metadata ([#226](https://github.com/terror/kotomori/pull/226) by [terror](https://github.com/terror))
- Escape terminal control characters ([#208](https://github.com/terror/kotomori/pull/208) by [terror](https://github.com/terror))
- Abort agent task on drop ([#200](https://github.com/terror/kotomori/pull/200) by [terror](https://github.com/terror))
- Validate tool rounds before emitting events ([#199](https://github.com/terror/kotomori/pull/199) by [terror](https://github.com/terror))
- Make `/quit` interrupt active runs ([#198](https://github.com/terror/kotomori/pull/198) by [terror](https://github.com/terror))
- Preserve partial output on errors ([#197](https://github.com/terror/kotomori/pull/197) by [terror](https://github.com/terror))

### Misc

- Simplify provider construction ([#255](https://github.com/terror/kotomori/pull/255) by [terror](https://github.com/terror))
- Inline `ToolResult::is_error` ([#254](https://github.com/terror/kotomori/pull/254) by [terror](https://github.com/terror))
- Separate tool definitions from execution ([#253](https://github.com/terror/kotomori/pull/253) by [terror](https://github.com/terror))
- Move transcript interpretation out of layout ([#252](https://github.com/terror/kotomori/pull/252) by [terror](https://github.com/terror))
- Extract `SessionComponent` from `ViewComponent` ([#251](https://github.com/terror/kotomori/pull/251) by [terror](https://github.com/terror))
- Borrow `Markdown` component text ([#250](https://github.com/terror/kotomori/pull/250) by [terror](https://github.com/terror))
- Add component wrapper methods ([#249](https://github.com/terror/kotomori/pull/249) by [terror](https://github.com/terror))
- Centralize text layout in `LineComponent` ([#248](https://github.com/terror/kotomori/pull/248) by [terror](https://github.com/terror))
- Give parents ownership of component spacing ([#247](https://github.com/terror/kotomori/pull/247) by [terror](https://github.com/terror))
- Separate scrolling from resume picker layout ([#246](https://github.com/terror/kotomori/pull/246) by [terror](https://github.com/terror))
- Make `State` fields `pub(crate)` and remove getters ([#245](https://github.com/terror/kotomori/pull/245) by [terror](https://github.com/terror))
- Separate session persistence from state transitions ([#244](https://github.com/terror/kotomori/pull/244) by [terror](https://github.com/terror))
- Construct components with struct literals ([#243](https://github.com/terror/kotomori/pull/243) by [terror](https://github.com/terror))
- Remove `home` dependency ([#241](https://github.com/terror/kotomori/pull/241) by [terror](https://github.com/terror))
- Replace lexiclean with `PathExt` ([#240](https://github.com/terror/kotomori/pull/240) by [terror](https://github.com/terror))
- Centralize terminal layout in composable components ([#236](https://github.com/terror/kotomori/pull/236) by [terror](https://github.com/terror))
- Introduce session summaries ([#235](https://github.com/terror/kotomori/pull/235) by [terror](https://github.com/terror))
- Remove redundant provider message accumulator ([#234](https://github.com/terror/kotomori/pull/234) by [terror](https://github.com/terror))
- Unify command execution lifetime and deadline ([#229](https://github.com/terror/kotomori/pull/229) by [terror](https://github.com/terror))
- Consolidate session settings and construction ([#228](https://github.com/terror/kotomori/pull/228) by [terror](https://github.com/terror))
- Make `State` fields private ([#227](https://github.com/terror/kotomori/pull/227) by [terror](https://github.com/terror))
- Use rusqlite checked integer conversions ([#225](https://github.com/terror/kotomori/pull/225) by [terror](https://github.com/terror))
- Let `App` own its event channel directly ([#222](https://github.com/terror/kotomori/pull/222) by [terror](https://github.com/terror))
- Read mock provider user text directly ([#221](https://github.com/terror/kotomori/pull/221) by [terror](https://github.com/terror))
- Expose tool invocation titles by tense ([#223](https://github.com/terror/kotomori/pull/223) by [terror](https://github.com/terror))
- Centralize command execution error conversion ([#216](https://github.com/terror/kotomori/pull/216) by [terror](https://github.com/terror))
- Remove redundant intermediate representations ([#215](https://github.com/terror/kotomori/pull/215) by [terror](https://github.com/terror))
- Share provider construction ([#214](https://github.com/terror/kotomori/pull/214) by [terror](https://github.com/terror))
- Make approval requests single-use values ([#213](https://github.com/terror/kotomori/pull/213) by [terror](https://github.com/terror))
- Consolidate run lifecycle bookkeeping ([#212](https://github.com/terror/kotomori/pull/212) by [terror](https://github.com/terror))
- Make conversation history canonical ([#211](https://github.com/terror/kotomori/pull/211) by [terror](https://github.com/terror))
- Unify submission handling ([#210](https://github.com/terror/kotomori/pull/210) by [terror](https://github.com/terror))
- Inline `State` event handlers ([#209](https://github.com/terror/kotomori/pull/209) by [terror](https://github.com/terror))
- Scaffold `kotomori-wasm` crate ([#207](https://github.com/terror/kotomori/pull/207) by [terror](https://github.com/terror))
- Rename `prompts` directory to `etc` ([#206](https://github.com/terror/kotomori/pull/206) by [terror](https://github.com/terror))
- Remove broken WSL bash workaround ([#205](https://github.com/terror/kotomori/pull/205) by [terror](https://github.com/terror))
- Move system prompt to prompts directory ([#203](https://github.com/terror/kotomori/pull/203) by [terror](https://github.com/terror))
- Add queued steering integration test ([#202](https://github.com/terror/kotomori/pull/202) by [terror](https://github.com/terror))
- Sort derive attributes alphabetically ([#196](https://github.com/terror/kotomori/pull/196) by [terror](https://github.com/terror))

## [0.2.0](https://github.com/terror/kotomori/releases/tag/0.2.0) - 2026-08-09

### Added

- Add composer prompt history ([#184](https://github.com/terror/kotomori/pull/184) by [terror](https://github.com/terror))

### Fixed

- Avoid leading transcript blank lines ([#188](https://github.com/terror/kotomori/pull/188) by [terror](https://github.com/terror))
- Keep unknown commands out of model context ([#187](https://github.com/terror/kotomori/pull/187) by [terror](https://github.com/terror))
- Fix clear racing active agent ([#186](https://github.com/terror/kotomori/pull/186) by [terror](https://github.com/terror))

### Misc

- Move `assert_matches` into crate root ([#194](https://github.com/terror/kotomori/pull/194) by [terror](https://github.com/terror))
- Refactor tool invocation architecture ([#193](https://github.com/terror/kotomori/pull/193) by [terror](https://github.com/terror))
- Tag persisted tool calls ([#192](https://github.com/terror/kotomori/pull/192) by [terror](https://github.com/terror))
- Move output decoding into executor ([#191](https://github.com/terror/kotomori/pull/191) by [terror](https://github.com/terror))
- Collapse presented frame into frame ([#190](https://github.com/terror/kotomori/pull/190) by [terror](https://github.com/terror))
- Separate composer from command menu ([#189](https://github.com/terror/kotomori/pull/189) by [terror](https://github.com/terror))
- Move selection handling into composer ([#183](https://github.com/terror/kotomori/pull/183) by [terror](https://github.com/terror))
- Inline request construction ([#182](https://github.com/terror/kotomori/pull/182) by [terror](https://github.com/terror))
- Use `Default` for provider sink ([#181](https://github.com/terror/kotomori/pull/181) by [terror](https://github.com/terror))
- Inline tool invocation helper ([#180](https://github.com/terror/kotomori/pull/180) by [terror](https://github.com/terror))

# Changelog

## [0.1.1](https://github.com/terror/kotomori/releases/tag/0.1.1) - 2026-08-08

### Added

- Add resume `--last` flag ([#156](https://github.com/terror/kotomori/pull/156) by [terror](https://github.com/terror))
- Store session data in SQLite ([#155](https://github.com/terror/kotomori/pull/155) by [terror](https://github.com/terror))

### Fixed

- Run command tool through shell ([#168](https://github.com/terror/kotomori/pull/168) by [terror](https://github.com/terror))
- Fix stderr result semantics ([#165](https://github.com/terror/kotomori/pull/165) by [terror](https://github.com/terror))
- Limit agent tool loop ([#164](https://github.com/terror/kotomori/pull/164) by [terror](https://github.com/terror))
- Enforce tool approval in agent ([#162](https://github.com/terror/kotomori/pull/162) by [terror](https://github.com/terror))
- Isolate agent events by run identifier ([#158](https://github.com/terror/kotomori/pull/158) by [terror](https://github.com/terror))

### Misc

- Update demo image in readme ([#178](https://github.com/terror/kotomori/pull/178) by [terror](https://github.com/terror))
- Add spacing before agent activity ([#177](https://github.com/terror/kotomori/pull/177) by [terror](https://github.com/terror))
- Add horizontal component padding ([#176](https://github.com/terror/kotomori/pull/176) by [terror](https://github.com/terror))
- Add spacing above footer ([#175](https://github.com/terror/kotomori/pull/175) by [terror](https://github.com/terror))
- Replace message rails with left gutter ([#174](https://github.com/terror/kotomori/pull/174) by [terror](https://github.com/terror))
- Standardize key labels ([#173](https://github.com/terror/kotomori/pull/173) by [terror](https://github.com/terror))
- Simplify approval choices ([#172](https://github.com/terror/kotomori/pull/172) by [terror](https://github.com/terror))
- Use semantic style roles ([#171](https://github.com/terror/kotomori/pull/171) by [terror](https://github.com/terror))
- Remove `ToolResult` message helper ([#170](https://github.com/terror/kotomori/pull/170) by [terror](https://github.com/terror))
- Remove `ToolResult` constructors ([#169](https://github.com/terror/kotomori/pull/169) by [terror](https://github.com/terror))
- Centralize transcript spacing ([#167](https://github.com/terror/kotomori/pull/167) by [terror](https://github.com/terror))
- Extract resume picker component ([#166](https://github.com/terror/kotomori/pull/166) by [terror](https://github.com/terror))
- Remove tool invocation indirection ([#163](https://github.com/terror/kotomori/pull/163) by [terror](https://github.com/terror))
- Inject executor from agent ([#161](https://github.com/terror/kotomori/pull/161) by [terror](https://github.com/terror))
- Enforce consistent field ordering ([#160](https://github.com/terror/kotomori/pull/160) by [terror](https://github.com/terror))
- Add `assert_matches` test helper ([#159](https://github.com/terror/kotomori/pull/159) by [terror](https://github.com/terror))
- Fix Japanese translation in readme ([#157](https://github.com/terror/kotomori/pull/157) by [casey](https://github.com/casey))
- Run integration tests on Windows ([#153](https://github.com/terror/kotomori/pull/153) by [terror](https://github.com/terror))
- Test resume picker cancellation ([#152](https://github.com/terror/kotomori/pull/152) by [terror](https://github.com/terror))
- Test resume with no saved sessions ([#151](https://github.com/terror/kotomori/pull/151) by [terror](https://github.com/terror))
- Test two-stage Ctrl-C behavior ([#150](https://github.com/terror/kotomori/pull/150) by [terror](https://github.com/terror))
- Test resume restores persisted model ([#149](https://github.com/terror/kotomori/pull/149) by [terror](https://github.com/terror))
- Test session tool and interruption round trips ([#148](https://github.com/terror/kotomori/pull/148) by [terror](https://github.com/terror))
- Test agent provider error recovery ([#147](https://github.com/terror/kotomori/pull/147) by [terror](https://github.com/terror))
- Add integration test step context ([#145](https://github.com/terror/kotomori/pull/145) by [terror](https://github.com/terror))
- Return errors for unexpected test exits ([#144](https://github.com/terror/kotomori/pull/144) by [terror](https://github.com/terror))
- Make mock provider instant by default ([#143](https://github.com/terror/kotomori/pull/143) by [terror](https://github.com/terror))
- Avoid graceful quit in integration tests ([#142](https://github.com/terror/kotomori/pull/142) by [terror](https://github.com/terror))
- Parallelize integration tests ([#141](https://github.com/terror/kotomori/pull/141) by [terror](https://github.com/terror))
- Refactor agent tests ([#140](https://github.com/terror/kotomori/pull/140) by [terror](https://github.com/terror))
- Consolidate event channel ([#139](https://github.com/terror/kotomori/pull/139) by [terror](https://github.com/terror))
- Factor out trailing blank line check ([#138](https://github.com/terror/kotomori/pull/138) by [terror](https://github.com/terror))
- Inline frame helper ([#137](https://github.com/terror/kotomori/pull/137) by [terror](https://github.com/terror))
- Move patch calculations into render plan ([#136](https://github.com/terror/kotomori/pull/136) by [terror](https://github.com/terror))
- Collapse row movement helpers ([#135](https://github.com/terror/kotomori/pull/135) by [terror](https://github.com/terror))
- Derive viewport state ([#134](https://github.com/terror/kotomori/pull/134) by [terror](https://github.com/terror))
- Simplify viewport initialization ([#133](https://github.com/terror/kotomori/pull/133) by [terror](https://github.com/terror))
- Inline full renderer ([#132](https://github.com/terror/kotomori/pull/132) by [terror](https://github.com/terror))
- Remove unreachable viewport catch-up ([#131](https://github.com/terror/kotomori/pull/131) by [terror](https://github.com/terror))
- Centralize full render viewport state ([#130](https://github.com/terror/kotomori/pull/130) by [terror](https://github.com/terror))
- Centralize logical row movement ([#129](https://github.com/terror/kotomori/pull/129) by [terror](https://github.com/terror))
- Simplify render planning ([#128](https://github.com/terror/kotomori/pull/128) by [terror](https://github.com/terror))
- Remove unused message component ([#127](https://github.com/terror/kotomori/pull/127) by [terror](https://github.com/terror))
- Consolidate line replacement ([#126](https://github.com/terror/kotomori/pull/126) by [terror](https://github.com/terror))
- Make `draw_frame` own render transactions ([#125](https://github.com/terror/kotomori/pull/125) by [terror](https://github.com/terror))
- Collapse `Diff` into `ChangedRange` ([#124](https://github.com/terror/kotomori/pull/124) by [terror](https://github.com/terror))
- Store only viewport top ([#123](https://github.com/terror/kotomori/pull/123) by [terror](https://github.com/terror))
- Simplify renderer cursor state ([#122](https://github.com/terror/kotomori/pull/122) by [terror](https://github.com/terror))
- Pass frames by ownership consistently ([#121](https://github.com/terror/kotomori/pull/121) by [terror](https://github.com/terror))
- Simplify cursor tracking ([#120](https://github.com/terror/kotomori/pull/120) by [terror](https://github.com/terror))
- Unify tail deletion with patch rendering ([#119](https://github.com/terror/kotomori/pull/119) by [terror](https://github.com/terror))
- Move concrete renderer impl before generic impl ([#118](https://github.com/terror/kotomori/pull/118) by [terror](https://github.com/terror))
- Move terminal ownership into renderer ([#117](https://github.com/terror/kotomori/pull/117) by [terror](https://github.com/terror))
- Collapse resize checks ([#116](https://github.com/terror/kotomori/pull/116) by [terror](https://github.com/terror))
- Simplify writable line iteration ([#115](https://github.com/terror/kotomori/pull/115) by [terror](https://github.com/terror))
- Remove redundant viewport arguments ([#114](https://github.com/terror/kotomori/pull/114) by [terror](https://github.com/terror))
- Remove redundant append condition ([#113](https://github.com/terror/kotomori/pull/113) by [terror](https://github.com/terror))
- Make line feed update cursor atomically ([#112](https://github.com/terror/kotomori/pull/112) by [terror](https://github.com/terror))
- Return early for unchanged frames ([#111](https://github.com/terror/kotomori/pull/111) by [terror](https://github.com/terror))
- Collapse `RenderPlanner` into `RenderPlan` ([#110](https://github.com/terror/kotomori/pull/110) by [terror](https://github.com/terror))
- Remove previous viewport ([#109](https://github.com/terror/kotomori/pull/109) by [terror](https://github.com/terror))
- Remove max lines rendered state ([#108](https://github.com/terror/kotomori/pull/108) by [terror](https://github.com/terror))
- Simplify render plans ([#107](https://github.com/terror/kotomori/pull/107) by [terror](https://github.com/terror))
- Remove `PatchPlan` enum ([#106](https://github.com/terror/kotomori/pull/106) by [terror](https://github.com/terror))
- Profile time to first draw ([#105](https://github.com/terror/kotomori/pull/105) by [terror](https://github.com/terror))

## [0.1.0](https://github.com/terror/kotomori/releases/tag/0.1.0) - 2026-08-06

### Added

- Stream conversations with reasoning and tool calls in a responsive terminal interface
- Run shell commands with explicit approval for privileged operations
- Persist sessions and resume previous conversations
- Configure models from a broad range of hosted and local providers
- Load project instructions and working directory context automatically
- Render incremental updates efficiently with frame-based differential output
