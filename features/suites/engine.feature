Feature: engine

  uorust reads a Cargo workspace and writes a Prism project: router proposals,
  admission that refuses ambiguity with typed refusals, and a byte-deterministic
  projection the PrismPM SDK checks.

  @UE-01 @build
  Scenario: uorust projects the fixture workspace into exactly the committed Prism project, which lexlean fmt, lexlean lock and prismpm check accept
    Given the fixture workspace in crates/uorust/tests/fixtures/thermostat
    When the suite exercises UE-01
    Then the fresh projection equals crates/uorust/tests/fixtures/thermostat-prism byte for byte

  @UE-02 @build
  Scenario: Two projections of the same workspace are byte-identical, for the fixture and for this workspace
    Given the fixture workspace and this workspace
    When the suite exercises UE-02
    Then each workspace projects to the same files with the same bytes twice

  @UE-03 @build
  Scenario: Admission refuses an ambiguous call, a feature without acceptance and a missing MSRV with typed refusals recorded as open claims, and emits no record for them
    Given a workspace whose call is ambiguous, whose enum is both an error and a state, whose functions are untested and which declares no rust-version
    When the suite exercises UE-03
    Then frontier.toml records ambiguous-call, ambiguous-fact, feature-without-acceptance and no-msrv refusals with status open
    And the Interface module declares no feature

  @UE-04 @build
  Scenario: Total functions over bool, unsigned comparisons and unit enums lift to LexLean definitions, closed assertions over them become decide theorems, and every other function is residue with a typed reason
    Given the fixture workspace
    When the suite exercises UE-04
    Then Behavior defines shouldHeat, withinBand, nextMode and halt with decide theorems from the fixture's assertions
    And frontier.toml records midpoint as arithmetic residue and parse_target as type residue

  @UE-05 @build
  Scenario: The engine's router equals model/routes.toml route for route and answers every router vector of that table exactly
    Given the route table in model/routes.toml
    When the suite exercises UE-05
    Then uorust::ROUTES lists the same routes in the same order
    And uorust::respond answers each non-workbench vector with its response

  @UE-06 @build
  Scenario: Every way a run can end without a projection is a typed UorustError variant with a negative test
    Given a missing workspace, a directory with no manifest, a malformed lockfile, a bad timestamp, a foreign output directory and a stale projection
    When the suite exercises UE-06
    Then each ends in its own UorustError variant

  @UE-07 @build
  Scenario: The gate checks the committed fixture projection and a fresh projection of this workspace with lexlean and prismpm
    Given the Justfile
    When the suite exercises UE-07
    Then vv runs the uorust recipe, which runs the three SDK checks on both projections

  @UE-08 @build
  Scenario: A public trait's methods are interface calls its module's feature names, and a method call through the trait resolves to the trait's declaration
    Given the fixture workspace, whose sensor module declares pub trait Sensor implemented by Fixed
    When the suite exercises UE-08
    Then Interface declares callThermoCoreSensorSensorRead and callThermoCoreSensorSensorCalibrated, and featureThermoCoreSensor names both and is accepted by the test that calls Fixed(20).read()

  @UE-09 @build
  Scenario: Each module with processes is its own OPM view beside its component's: the component is the object, the module's functions are its processes, and each process zooms into the processes it calls in the module
    Given the fixture workspace, whose config module's load_target calls parse_target
    When the suite exercises UE-09
    Then Design declares the view opmModuleLibThermoCoreConfig with an invocation and a zoom from load_target to parse_target, and one view per other module

  @UE-10 @build
  Scenario: The Behavior and SupplyChain modules take their titles from uorust.titles, a glossary package the projection carries and locks
    Given the fixture workspace
    When the suite exercises UE-10
    Then Behavior is titled Lifted Rust behavior and SupplyChain Locked supply chain, both use uorust.titles@1.0.0, and lexlean.toml and lexlean.lock name language/uorust.titles

  @UE-11 @build
  Scenario: Unsigned arithmetic whose overflow the code names, signed integers, strings, structs, tuples, Option, Result with ?, slices with structural recursion, integer matches and string format! lift to LexLean definitions that lexlean verify accepts, with the Lean axioms they need declared
    Given the fixture workspace, whose band module uses checked, wrapping and saturating arithmetic, i64, &str, a struct, a tuple, Option, Result, a slice and format!
    When the suite exercises UE-11
    Then every band function is a Behavior definition, plain + in midpoint stays arithmetic residue, and the uorust recipe runs lexlean verify on both projections

  @UE-12 @build
  Scenario: A RustSec advisory that affects a locked package's version is a Risk on the supply chain, answered by the advisory gate or accepted where deny.toml ignores it with its reason; one nothing answers is refused, and a run without a database records that none was consulted
    Given the advised fixture, whose Cargo.lock pins smallvec 0.6.9, with five copied RustSec advisories and a deny.toml that ignores RUSTSEC-2018-0018
    When the suite exercises UE-12
    Then Security holds a Risk for each of the four advisories that affect 0.6.9, an AcceptedRisk for the ignored one, failing gate measurements for the rest, and the SDK accepts the projection

  @UE-13 @build
  Scenario: Every feature of this workspace's own projection is admitted: each library module and binary entry point is exercised by a test, doctest or example, directly or through a helper of the test's file
    Given this workspace, whose repo-model codegen and xtask binary have their own tests
    When the suite exercises UE-13
    Then frontier.toml records no feature-without-acceptance refusal, and Interface declares featureRepoModelCodegen and featureXtaskMain

  @UE-14 @build
  Scenario: uorust run on its own source reproduces its hand model: every hand component, call, threat, control and quality measure in app/src is paired with the derived record that states the same fact or listed as outside the code with a reason, the hand route table equals uorust::ROUTES, and the drift is 0
    Given this workspace and the hand model in app/src, with crates/uorust/tests/fixpoint.toml pairing their records
    When the suite exercises UE-14
    Then every paired record on both sides states its fact, every checked hand record is paired or outside, the route tables agree, and the drift is 0

  @UE-15 @build
  Scenario: Iterator chains, inherent methods, read-only maps, early returns and for loops lift
    Given the thermostat fixture, whose roster module uses iterator chains with closures, methods taking self, BTreeMap, HashMap and BTreeSet reads, early returns, let else, tuple lets and for loops that push onto locals
    When the suite exercises UE-15
    Then every roster function and method is a LexLean definition, each chain a helper with recursive_argument, no roster function is residue, and lexlean verify passes on the committed projection

  @UE-16 @build
  Scenario: A lifted function never turns unlifted
    Given this workspace, the thermostat fixture and their committed lift registers
    When the suite exercises UE-16
    Then every function of product code counted from the source has exactly one typed row keyed by its κ, a divergence appears on lifted rows only and the register keeps it, no κ a committed register records as lifted is decided otherwise, this workspace's register is current, a planted function whose callee stops lifting is refused by the register, by uorust write and by uorust check, and an unchanged function counted under another construct while the candidate does not show its own gone for it is refused against its parent's register, while one whose construct is shown gone moves on, an inline module's homonym of a function is a row of its own path, and the frontier's type construct row names the file and line of the declaration each name of its chain means where it is written, every configuration's declaration of a type included

  @UE-17 @build
  Scenario: The lift translates MIR mechanically
    Given the mir-path fixture, its committed verdict register and the vendored MIR definition of the pinned toolchain
    When the suite exercises UE-17
    Then every MIR kind has a coverage row, the trial projection lists a loop helper with its measure and decrease theorems and a theorem per obligation, std's own MIR instantiated at a call's types, a std model from the table with a mutable borrow returned by its backward function, and a promoted constant lowered from its own body, the mutable borrow of a parameter is a residue row naming its MIR cause, the proved translation lifts, the refused one is residue naming the verifier's diagnostic, and a verdict of another digest admits nothing

  @UE-18 @build
  Scenario: The translator certifies itself and only shrinks by hand
    Given this workspace's lift register and the certified translator's manifest, and the parent commit's
    When the suite exercises UE-18
    Then each lifted translator function is a production root, a root the compiler finds ineligible is refused with its diagnostic, every certified source matches the SHA-256 its bundle records, the share counts the translator functions reachable from the translate entry and those certified, and a commit with more uncertified translator functions than its parent is refused naming each new one and its cause
    And only the functions the owner's exception inventory lists by exact path are left out of that count, so an unlisted new function still fails beside a listed one, and a stale, certified, pattern, count, unbounded or prematurely dropped exception entry is refused

  @UE-19 @build
  Scenario: Every body of core is embedded and its evaluator checked against rustc
    Given core's MIR dumps, rust-src at the pinned toolchain and the MIR semantics module
    When the suite exercises UE-19
    Then every body is a value of the MIR datatype whose kinds are rustc's, a long list nests no deeper than its root, the constructs the evaluator does not define are read from its source, each register row records its embedding and what blocks it, and each sampled case is a theorem that the evaluator returns what rustc's build returned

  @UT-01 @build
  Scenario: A method that writes its own struct threads it
    Given a planted crate whose struct has setters taking &mut self and one taking &mut self that returns a value
    When the suite exercises UT-01
    Then each setter lifts as the function from the struct to its new value, a field write binds the record the model's threadedRecord gives with every other field projected from the value before it, the last write to a field wins, and the method that returns a value is a residue row naming its &mut self receiver

  @UT-02 @build
  Scenario: How the program holds each type is stated beside the lift
    Given dumps holding a type behind Rc of RefCell, one behind Arc, one through a raw pointer, one with a cell three fields down, a crate type named Cell, and records of a declared and an undeclared configuration
    When the suite exercises UT-02
    Then each record carries a holding row per printed type, the frontier states each struct or enum a declared configuration's record holds as owned, shared or interior-mutable with the chains it is held in, a type is held as its fields hold, the crate's own Cell is no cell, a type no record holds and a record of an undeclared configuration state nothing, and every lift row and count is as it was without the records

  @UE-22 @build
  Scenario: A write through a nested place threads it
    Given a planted crate whose struct holds a tuple of a fixed array and a key, with setters writing an item of the tuple and a literal index of the array, and one writing an index it computes
    When the suite exercises UE-22
    Then each setter lifts, its index write rebuilds the array with the written element and every other kept, its item write is the model's record write of the tuple, and the setter with a computed index is a residue row naming the place

  @UE-23 @build
  Scenario: Bytes, flags and unit enums convert by the prelude's definitions
    Given a planted crate whose struct holds an amount as eight little-endian bytes, a flag and a state byte, with a getter and setters converting them, and an enum whose source sets a discriminant as an expression
    When the suite exercises UE-23
    Then the getter and the setters lift to the prelude's fromLeBytes, leBytes and bitOf and to the match from each variant to its index, and the cast of the enum whose discriminant is an expression is a residue row naming them

  @UE-24 @build
  Scenario: A crate reads the types of the workspace crates it depends on
    Given a planted workspace whose second crate imports the first crate's error enum through a nested use group and names it by its full path, and whose third crate does not depend on the first
    When the suite exercises UE-24
    Then the second crate's functions that return or build the enum lift, and the third crate's function that names it is a residue row naming the type

  @UE-25 @build
  Scenario: An error converts by its From implementation
    Given a planted crate whose function returning a program error applies `?` to a result of a token error, whose other function returns a token error `into` a program error, an implementation of From of the token error for the program error, and a function applying `?` where no conversion exists
    When the suite exercises UE-25
    Then the first two functions lift, each error path applying the lifted from, and the third is a residue row naming the `?` of another type

  @UE-26 @build
  Scenario: Self and its associated types name the impl
    Given a planted crate whose enum implements TryFrom of a byte returning Result of Self and Self::Error, a struct method calling that try_from on its byte field, and another calling it on a flag
    When the suite exercises UE-26
    Then the try_from and the method calling it on the byte lift, and the method calling it on a flag is a residue row naming try_from

  @UE-27 @build
  Scenario: An integer read as a fieldless enum is its variant
    Given a planted crate whose enum sets discriminants 5 and 9 and leaves the next unset, a function transmuting a byte matched by 5 or 9..=10 into it, another transmuting a byte matched by 5..=6, and a cast of the enum to a byte
    And planted crates that bind a local core, rename a crate to core, use a crate as std, invoke an item macro or carry a foreign attribute, and enums with no repr, repr(u16) or repr(C, u8)
    When the suite exercises UE-27
    Then the first transmuting function and the cast lift, the cast giving each variant its discriminant, and the second transmuting function is a residue row naming the unsafe block
    And a same-named transmute and every planted crate and enum leave the transmuting function unlifted

  @UE-28 @build
  Scenario: Account metas and branch hints lift by their models
    Given a planted crate whose dependencies are solana-instruction, solana-pubkey and pinocchio, with a function pushing AccountMeta::new and AccountMeta::new_readonly onto a vector and another testing likely and unlikely
    And Cargo.lock locks the packages the models pin on the crate's own edges
    And planted crates whose dependency on solana-pubkey has another source, another version, a manifest or lock patch, a rename, an optional activation, an inactive cfg, its default features off, two locked versions, no lock, a stale lock of the crate or of the requirement, no edge or a mismatched edge
    And a planted crate whose dependencies include solana-instruction but not solana-pubkey
    And a planted crate with a local Pubkey type, and one whose own source file's path spells a model
    When the suite exercises UE-28
    Then both functions lift, the metas writable and read-only as their constructors set them
    And each planted dependency that is not the pinned package is one open unbound-foreign-model refusal naming why, and its key function does not lift
    And the local Pubkey keeps its own field, and the file spelling a model refuses the projection

  @UE-29 @build
  Scenario: On a host compiled with no directory links, neither Unix symbolic links nor Windows directory symbolic links, embedding a registry crate (`uorust crate --library`) is refused as a typed tool error naming Linux, macOS or WSL before anything is fetched or its register is touched, and never copies a source directory in place of the link its library root needs, so it never reads files that can differ from the sources; the crate census without `--library`, core, std, project and check use no links and build on such a host
    Given a seeded register and a host compiled without directory links
    When the suite exercises UE-29
    Then the embedding refuses as a typed tool error naming Linux, macOS or WSL before any work, the register is byte for byte as it was, and nothing is copied or created

  @UE-30 @build
  Scenario: A projection writes a facet module beyond the SDK's max_file_bytes as ordered parts, each a module of whole separate records within the limit, cited by the part that holds each record, with the same records, identities and refusals as the module whole; a module that cannot be parted, such as a single record beyond the limit, is refused with the typed ModuleTooLarge naming the module and its size
    Given a projected facet module of separate records beyond the stated max_file_bytes
    When the suite exercises UE-30
    Then the module is written as parts within the limit with every record once and cited by its own part, and a single record beyond the limit is refused with ModuleTooLarge naming the module and its size

  @UE-31 @build
  Scenario: A string or character literal whose scalar sequence Unicode NFC would change has no LexLean spelling (LexLean source is NFC, LLL1003, and its canonical form writes characters raw), so its function is residue with the stated reason that it is not NFC, and no scalar is normalized or escaped; an NFC literal of any plane still lifts character for character
    Given functions with a literal NFC would change, as a character, a string and a match-range bound, and functions with NFC literals of several planes
    When the suite exercises UE-31
    Then each literal NFC would change is residue stating it is not NFC, no scalar is altered, and every NFC literal lifts character for character

  @UE-32 @build
  Scenario: Embedding a registry crate (`uorust crate --library`) links each source directory its library root needs with the host's own directory link, a Unix symbolic link or a Windows directory symbolic link, never a copy; the library root's core, alloc and std are linked before anything is fetched, so a host that refuses the link, as Windows does without Developer Mode or an elevated shell, is refused as a typed tool error naming that remedy and the host's reason, with a seeded register byte for byte as it was and the work directory removed; and every other link the embedding makes, with the layouts check over them, precedes the first change to the register
    Given a seeded register, a library with core, alloc and std, and a host that refuses directory links
    When the suite exercises UE-32
    Then a native directory link resolves to its source, the refused embedding names Developer Mode or an elevated shell and the host's reason before any fetch, the register and the sources are byte for byte as they were, and the work directory is gone

  @UE-33 @build
  Scenario: A path the facts hold reads the same on Windows as the paths cargo reports: a verbatim disk or UNC root is read without its prefix, another device namespace keeps it, and spans are relative to the workspace as on Linux; on Windows a path dependency is inside the workspace only by its normalized components, never as a sibling sharing a text prefix and never from a lossy path, and off Windows membership is the native component test, never collapsing a literal backslash or a distinct non-UTF-8 component
    Given verbatim disk, UNC and device-namespace roots, workspace descendants and siblings, and Unix paths with a literal backslash or non-UTF-8 components
    When the suite exercises UE-33
    Then verbatim disk and UNC roots read as cargo's paths with spans relative to the workspace, a device namespace keeps its prefix, siblings and lossy paths are never inside, and Unix membership keeps every literal component

  @UE-37 @build
  Scenario: Offsets of an array's element pointer count its elements
    Given synthetic core MIR that casts array and slice pointers to element pointers and offsets them, with wrappers stating the native outcomes
    When the suite exercises UE-37
    Then each defined offset, one past the end included, reads what the native build reads, an offset outside the array or a read one past the end is undefined behavior, and a wrapping offset outside the array is a model limit, never undefined behavior
    And a cast back to the array pointer reads the whole array, a cast back from an interior element is a model limit, and an offset of a zero-sized element keeps its address

  @UE-21 @build
  Scenario: Every numeric literal of a workspace gets a home by extraction and rewrite
    Given small synthetic workspaces and figure registers written for them
    When the suite exercises UE-21
    Then every numeric literal is a site at its place with a key an unrelated edit keeps, the writer expands each figure to its own token, a rewrite names the figure and a second changes nothing, what cannot be placed is refused with its reason, a line that reads its column is refused unless the rules declare columns not behaviour, when the site is placed and the columns it moves are recorded, a layout that would move a line is refused under that declaration too, the gate holds the workspace to its register, a rewritten function lifts to the definition and κ it had, and a figure's call no literal is read for is refused with its cause

  @UE-38 @build
  Scenario: A literal holding a byte-order mark is residue, never written
    Given functions comparing a character with U+FEFF and returning a string that starts with it
    When the suite exercises UE-38
    Then each is residue with the stated reason, no U+FEFF is written to the projection, and U+2060 still lifts

  @UE-39 @build
  Scenario: A vector extended from a slice appends it
    Given functions that push a tag and extend a vector by an amount's little-endian bytes and by another slice, and a text extended so
    When the suite exercises UE-39
    Then each vector is rebound to the list followed by the slice's elements, and the text's update is residue

  @UE-40 @build
  Scenario: A function that writes through its one &mut parameter threads it
    Given functions returning nothing that write literal indexes of a `&mut [u8]` buffer, a field of a `&mut` struct and an index of a `&mut` array under a condition, and functions that move, shadow, capture, pass on, dereference or write the borrow by a method the lift does not read
    When the suite exercises UE-40
    Then each writer lifts as the function to its buffer's new value with every other element kept, each other use is a residue row naming the borrow, and a function that returns a value beside the write or takes two borrows is a residue row naming the type

  @UE-41 @build
  Scenario: A generic parameter nothing names is erased
    Given a function bounding a type parameter its parameters, result and body never name, one with an unnamed const parameter beside a lifetime, and functions naming their parameter by a type, a path, a turbofish, a macro or a const value
    When the suite exercises UE-41
    Then the unnamed parameters are erased and each such function lifts as a function of its value parameters, and each function naming its parameter is a residue row as generic

  @UE-42 @build
  Scenario: Embedded-closed bodies are a measure apart from the lift
    Given a projection with `--embedding` over records of every declared configuration, bodies closed in all of them, a body open in one, one that drops or calls a value, and registers misstating an embedded row's κ, function, count or digest
    When the suite exercises UE-42
    Then the register states the closure counts and one embedded row per closed function, every row keeps its table and the lift counts, totals and queue are identical without `--embedding`, the open bodies are not embedded, and each misstated register is refused, and `uorust admit --parent` refuses a candidate that reopens a closed κ, drops one of its configurations or states no measure, admits one that lifts it or keeps it closed, admits a reopening only under `--reopen` of exactly that κ, and refuses an authorization of a κ that is not closed or not reopened

  @UE-43 @build
  Scenario: Each library package is a native-library project of its own admitted closure
    Given workspaces of several library packages, one with a root that takes a function, two packages giving their libraries one name, a binary named like a library, and packages whose repository is http, whose version is a pre-release, or whose tests state no claim
    When the suite exercises UE-43
    Then each package with an admitted root and a claim is a project under library/ holding only its own roots' closure, the workspace project states no library, the refused root is a library-root row naming its cause while the rest is kept, neither the same-named library nor the binary adds a root, and each package the profile cannot hold is an undefined-slot row naming the field or the empty list with no project written

  @UE-44 @build
  Scenario: Inert dependency string data does not taint figure rewrites
    Given a dependency resource that is one string literal and mentions a tracked callee
    When the suite exercises UE-44
    Then inert data introduces no location reader while malformed source remains unknown and real readers remain detected

  @UE-45 @build
  Scenario: Qualified associated functions retain their acceptance roots
    Given two owners with an associated function of the same short name, and two packages whose libraries share one crate name
    When the suite exercises UE-45
    Then each qualified assertion binds its own lifted function, an unknown owner is refused, and the shared crate name resolves to the reader's own library or to nothing

  @SB-02 @build
  Scenario: Exported numeric parameter macros of workspace libraries preserve the surface lift
    Given a workspace library and its renamed path dependency exporting numeric parameter macros
    When the suite exercises SB-02
    Then the direct and constant-mediated literal macros lift, conditional, ambiguous, argument-taking and unknown macros stay residue, and the source is not rewritten

  @SB-03 @build
  Scenario: A library embedding resolves crate-relative impl spans against the defining crate's sources
    Given dumps of two mounted library crates whose crate-relative impl spans name the same file, and one library-qualified span
    When the suite exercises SB-03
    Then each body is named by its own crate's impl type, an unmounted crate borrows no same-named file, and the qualified span reads the library tree

  @SB-04 @build
  Scenario: A recursive descent names one of the caller's own parameters
    Given a recursive call with more arguments than the caller has parameters, a valid descent on a slice tail, and the same call with no parameters
    When the suite exercises SB-04
    Then the call past the parameters and the parameterless call are typed form residue, and the valid descent records its one parameter without a panic

  @SB-05 @build
  Scenario: Surface definitions are ordered across files by the calls their expressions name
    Given definitions from several files, one mutual pair, and a string literal that spells calls
    When the suite exercises SB-05
    Then every callee precedes its callers, the mutual pair stays adjacent, nothing is dropped and the string creates no dependency

  @SB-11 @build
  Scenario: Locked JSON data can pass through a formal function without losing its representation
    Given serde_json 1.0.114 pinned to its registered archive checksum
    When the suite exercises SB-11
    Then identity, tuple and enclosing-field functions lift over Prelude's JSON carriers with the six source variants and numeric storage alternatives
    And comparisons without a faithful equality model remain unlifted
    And recursive JSON native exports are refused individually under the pinned library profile
    And replacing the archive checksum refuses the carrier reading

  @SB-14 @build
  Scenario: An owned slice pointer keeps its ordered elements
    Given functions over Box, Rc and Arc slices, an Rc slice field, its owner count and an Rc slice of cells
    When the suite exercises SB-14
    Then transport, length and cloning lift over the ordered element list, while the owner count and the cell elements remain refused

  @SB-15 @build
  Scenario: A locked default bit vector keeps its logical bits
    Given bitvec 1.0.1 pinned to its registered archive checksum
    When the suite exercises SB-15
    Then transport and logical length lift over the Boolean sequence, by the prelude path and the vec path
    And capacity, raw backing storage and a non-default storage parameter remain refused
    And replacing the archive checksum refuses the reading

  @SB-20 @build
  Scenario: Native lowering reuses the lock-admitted registry carriers
    Given BigInt, BigRational, JSON and default BitVec values passed through looping functions under their registered archive checksums
    When the suite exercises SB-20
    Then each function is a native candidate over its source carrier, JSON equality is not admitted, and a wrong BigInt checksum removes its candidate

  @SB-27 @build
  Scenario: Native numeric observations follow the locked stored values
    Given BigInt and BigRational observations, identities and ratio accessors called through num-traits in looping functions under their registered archive checksums
    When the suite exercises SB-27
    Then each observation is a native candidate, an unsupported method is not, and a wrong BigInt checksum removes the candidates

  @SB-35 @build
  Scenario: Native readonly shared owners use the existing content representation
    Given immutable records owned by standard Rc and Arc pointers
    When the suite exercises SB-35
    Then native functions that construct, clone and read those records are candidates over their contents
    But reference counts, pointer identity, shared mutable cells and unrelated owners retain typed refusals

  @SB-78 @build
  Scenario: A locked registered number alias keeps its admitted type reading
    Given num-bigint 0.4.8 and num-rational 0.4.2 locked to their registered archive checksums
    When the suite exercises SB-78
    Then BigRational and BigInt transport lifts by a use and by its path, no stored ratio pair is compared, and a wrong checksum or a replacing Cargo configuration keeps the reading unlifted

  @SB-08 @build
  Scenario: MIR method homonyms keep stable qualified names
    Given three modules with equally named conversion methods and their actual compiler MIR
    When every body or only the last module's method is translated on trial
    Then every method has its own candidate and the last method keeps the same declaration name in both views
    And a method no other candidate shares a name with keeps the name and digest it has alone

  @SB-09 @build
  Scenario: Native MIR proof work is bounded by dependency components
    Given dependent translations, mutually recursive translations and a positive batch budget
    When the prover plans and executes its trials
    Then every eligible translation is scheduled once after its dependencies, recursive components remain together, and each trial holds at most the budget
    And a verifier diagnostic on a declaration's opening line names that declaration, never the preceding one
    But zero budgets, dangling dependencies and a recursive component larger than the budget are refused before verification

  @SB-10 @build
  Scenario: The MIR dump flags encode every pre-LLVM body into metadata
    Given a library with a loop, an unused private function, a generic, a closure and an impl method, compiled linked, with the dump flags, and with the dump flags less the forced encoding
    When the suite exercises SB-10
    Then the dump flags write metadata and no native archive with the linked inventory byte for byte, and the build without forced encoding differs

  @SB-16 @build
  Scenario: Proof refresh reuses observations without trusting stale proofs
    Given SDK-proved translations whose prior records contain observed axiom policies
    When one translation digest is made stale
    Then the prover puts it on trial with the prior policies as hints and the record keeps its stale digest
    And the actual SDK decides its refreshed proof, and unchanged replay uses zero verifier calls
    But incorrect policy hints require corrective SDK diagnostics and another verification

  @SB-21 @build
  Scenario: Verification produces scoped reusable feedback
    Given candidates on trial
    When the prover submits their trial to the verifier
    Then it type-checks and then proves only the Behavior module and its dependency closure
    And it keeps the verifier's structured result beside the trial
    And the actual SDK proves compatible candidates and refuses an overflowing one
    And unchanged replay performs no new verification and retains the same verdicts

  @SB-24 @build
  Scenario: Compiler-input selection preserves proof history
    Given an SDK-decided register with proved and refused translations
    When the prover replays one compiler body and then all compiler bodies
    Then it retains the other selection's actual verdicts and performs zero verifier runs
    But a live translation with a stale digest still needs actual verification

  @SB-28 @build
  Scenario: Proof campaigns publish their own measured completion position
    Given compiler inputs and an existing actual SDK verdict register
    When prove writes a requested machine report
    Then it writes the final projection and reports its census, remaining functions and blockers with exact byte bindings
    And unchanged proofs require zero verifier calls without claiming full-project SDK acceptance
    But a foreign projection directory is a typed refusal and its files are preserved

  @SB-32 @build
  Scenario: Feedback uses the exact root trial module
    Given a root proof obligation and a lexicographically earlier library Behavior module in the trial
    When the verifier points to the root obligation's opening line
    Then UORust attributes the feedback to the root declaration and records its refusal at once

  @SB-37 @build
  Scenario: A blocked partial caller preserves its complete-context record
    Given decisions of a caller and its transitive callees
    When a partial compiler selection retains the caller but omits a transitive callee
    Then the caller remains unadmitted without erasing any cached decision, even one of another digest
    And restoring complete compiler inputs requires zero verifier calls
    But an eligible translation of another digest is on trial again

  @SB-58 @build
  Scenario: A shared kernel keeps its observed policy whichever owner comes first
    Given two translations sharing one generated kernel
    When only one owner carries the verifier's observation of that kernel
    Then the kernel is declared once with that observation, in either emission order
    And its statement and proof stay as generated
    But an observation transfers only to a declaration of identical content, and the SDK still checks it
  @SB-19 @build
  Scenario: Native aggregates retain their field representations
    Given source structures and native tuples, arrays, options and variants holding a signed integer whose source and native representations differ, and an unsigned tuple function
    When the suite exercises SB-19
    Then each signed read and construction crosses through its admitted exact conversion kernel and, like the compatible tuple, is a translation candidate
    But a representation change no admitted kernel converts stays typed field representation residue

  @SB-33 @build
  Scenario: Native enum matches keep their evidence across reference copies
    Given native functions matching a tuple of enum references, a gate with an optional reference, and an enum rebuilt between two matches
    When the suite exercises SB-33
    Then each is a translation candidate, binding the matched value's fields rather than a temporary local's

  @SB-41 @build
  Scenario: Compiler control-flow regions compose through explicit exit states
    Given native functions with doubly and triply nested loops, an early return, labelled continue and break exits, and a nested loop writing through a mutable borrow
    When the suite exercises SB-41
    Then the loop functions are translation candidates whose nested helpers return explicit exit and return constructors, and the borrowed region is refused

  @SC-14 @build
  Scenario: The MIR reader keeps nullary constructors whose owners hold compound types
    Given compiler-printed nullary constructors whose owners hold a tuple, an array, a nested Result and a function pointer, and two malformed owners
    When the suite exercises SC-14
    Then each keeps its owner and variant as an aggregate with no fields, and the malformed owners stay unmodeled

  @SB-56 @build
  Scenario: Overlapping method names retain distinct compiler definition identities
    Given two impls whose methods erase to one owner/method path, a repeated compiler source identity, and an inherent method sharing a trait method's name
    When the suite exercises SB-56
    Then each impl span keeps its own body, the repeated identity keeps none, and only a registered trait method satisfies the trait call's fallback

  @SB-87 @build
  Scenario: Compiler-owned plain integer arithmetic shares the modular intrinsic kernels
    Given plain and unchecked fixed-width integer operations in a body lowered in core's scope and in a workspace body, a usize whose width differs between targets, and a boolean operand
    When the suite exercises SB-87
    Then core's plain operations lower through the wrapping kernels with no range theorem, the unchecked operation and the workspace operation keep their range theorems, and the varying width and the boolean stay refused

  @SB-79 @build
  Scenario: Qualified field and signature types retain their declaring scope
    Given two modules declaring different types with the same short name, and a holder that uses a qualified type and a conflicting bare imported type
    When the suite exercises SB-79
    Then both field getters and the qualified signatures lift with the types their written paths identify, and an unresolved qualified path remains refused

  @SB-18 @build
  Scenario: Renamed imports keep their declared type without rebinding generic parameters
    Given a module importing a workspace type under two new names, one spelled like a function's own type parameter
    When the suite exercises SB-18
    Then the fields and signatures written with the renamed import lift with the declared type, and the generic function's parameter is not read as the import

  @SC-03 @build
  Scenario: Enum tags keep the variant present at the compiler read
    Given native bodies that read an Option's discriminant before replacing the Option and then return the saved tag, switch on it or store it into a tuple field, and one that stores the tag into a boolean field
    When the suite exercises SC-03
    Then each lowers exactly as the body that reads the original Option directly, a read after the replacement observes the replacement, and the boolean store stays refused

  @SB-88 @build
  Scenario: Reinterpret casts share the transmute representation kernel
    Given MIR `Transmute` casts from a word to its byte array, to a char, from a byte slice to a str, from a raw pointer to a NonNull view and from a wider word to a byte array, on one target and on targets whose byte orders differ
    When the suite exercises SB-88
    Then the word and its bytes relate, the char and the str carry their validity obligations, and the pointer view, the size change and the mixed byte orders stay refused

  @SB-57 @build
  Scenario: Compiler trait calls bind through scoped Rust type identities
    Given trait impls of one generic trait at two arguments (one through an alias), an inherent method and a same-named unrelated trait sharing an owner and method name
    When the suite exercises SB-57
    Then each qualified call binds the one definition its owner and trait identities name, the inherent method and the unrelated trait are never chosen, and a shared identity is refused

  @SB-63 @build
  Scenario: Compiler-generated dependencies import their actual closed bodies
    Given derived Clone and PartialEq impls, one in a nested module, called from source functions, and a promoted constant whose graph label names its parent
    When the suite exercises SB-63
    Then each derived method is catalogued by its qualified identity and imported into its callers, the constant is not a method, and a changed body, source, configuration or escaping path refuses the catalogue

  @SB-68 @build
  Scenario: Compiler aggregate forms follow the admitted declarations
    Given a record-shaped enum variant built with its fields out of order, a tuple struct of a capitalized module, and aggregates with duplicate, missing, unknown or mixed fields
    When the suite exercises SB-68
    Then the variant is built with its fields in declared order, the module's struct is a struct, and each malformed aggregate is refused

  @SB-23 @build
  Scenario: Native hash collections reuse unordered carriers
    Given standard maps and sets with default and explicit hasher types
    When the suite exercises SB-23
    Then compiler-derived countdown loops that transport them are candidates over the unordered collection models and a workspace homonym retains its own type
    But hasher inspection, iteration order and unsupported element types stay unlifted

  @SB-38 @build
  Scenario: Readonly hash-map operations reuse model-owned lookup semantics
    Given unordered maps with primitive keys and keys with admitted derived equality
    When the suite exercises SB-38
    Then native code that searches entries or queries their size is a candidate over the shared lookup models
    But custom key equality, hasher observations and unordered iteration remain unadmitted

  @SB-39 @build
  Scenario: Function items reuse their admitted value semantics
    Given admitted immutable workspace functions and standard Rc or Arc content borrows
    When the suite exercises SB-39
    Then native Option mapping that passes those functions as values is a candidate over their admitted signatures
    But mutable signatures, custom owners and incompatible targets remain unadmitted

  @SB-42 @build
  Scenario: Compiler calls import shared source semantic models
    Given compiler-owned standard calls with exact immutable source and native type bindings, and compiler closure bodies with immutable captured schemas
    When the suite exercises SB-42
    Then native lowering imports the source translator's existing semantic declarations across unrelated standard receiver families and callback values
    But partial panic models, divergent readings, mutable inputs and captured state, and custom owners remain refused

  @SB-55 @build
  Scenario: Parameterless source models remain applications at the compiler boundary
    Given native calls returning values from admitted parameterless source definitions
    When the suite exercises SB-55
    Then native lowering applies each parameterless definition in returned values, constructed fields and mutable state
    But no parameterless definition is read as a bare value

  @SB-59 @build
  Scenario: Existing semantic models serve receiver and associated compiler calls
    Given existing source models for immutable standard values
    When the suite exercises SB-59
    Then native lowering imports the existing source meaning for associated factories as well as receiver calls
    But unrelated namespaces and incompatible state interfaces remain refused

  @SC-04 @build
  Scenario: Callers import closed free functions of literal path modules
    Given two literal path modules outside the source directories, each with a free function of one name, and a module declared under complementary cfgs
    When the suite exercises SC-04
    Then each caller imports its own module's function through its compiler body, generic, conditional and outside modules contribute none, and a changed module is refused

  @SC-05 @build
  Scenario: A native residue selects another compiler representation of the same function
    Given paired compiler bodies with a common source identity and interface
    When normal lowering of the primary body leaves a residue
    Then the runtime body can enter the same dependency and SDK proof gates
    But a changed compiler body cannot supply another function's implementation

  @SC-06 @build
  Scenario: A blocked transitive call selects a closed compiler provider
    Given a caller whose primary body calls a native function that leaves a residue
    When its paired runtime body calls only provided functions
    Then the runtime body is selected and records the blocked call as its primary residue
    But a provider that still reaches an unavailable function is pruned and the primary body is kept wherever it closes

  @SC-15 @build
  Scenario: The native provider domain keeps its greatest closed set
    Given native functions with ordered alternative providers, some reaching an unavailable function
    When the provider domain is solved
    Then every function of the greatest dependency-closed set takes its earliest viable provider and each incidence is visited at most twice
    And a full trial lists the provider relation with the selected witness

  @SC-09 @build
  Scenario: A refused closure uses its paired runtime body
    Given a closure whose primary body leaves a residue and its paired runtime body with the same capture layout
    When its caller is translated from the caller's own primary body
    Then the closure is translated from its runtime body and the caller lifts
    But a runtime body with changed capture types, names or fields supplies nothing, and one naming another closure is refused

  @SC-10 @build
  Scenario: Implementations of one method path keep their own compiler pairs
    Given two trait implementations of one owner and method name, each with a residue and a paired runtime body
    When each is translated by its compiler source identity
    Then each recovers from its own pair, recorded with its own digests
    But removing one pair leaves that implementation unrecovered and the other recovered

  @SC-11 @build
  Scenario: A refused generated dependency is imported from its paired body
    Given a caller of a macro-generated implementation whose primary body leaves a residue
    When only the dependency's catalogue-bound pair is kept
    Then the dependency is imported from its runtime body in its own frame and the caller lifts from its primary body
    But without the pair the caller stays unlifted

  @SC-16 @build
  Scenario: Literal path modules carry their unit enums across the compiler ABI
    Given two literal path modules that each return their own enum of the same variants in opposite orders
    When native callers match on each module's result
    Then each enum is declared under its own content-bound name in its declared order and both callers lift
    But conditional variants, data variants and explicit discriminants supply no enum

  @SB-44 @build
  Scenario: Compiler dependencies reuse generic source definitions and dictionaries
    Given source-lifted generic definitions and coherent trait implementation signatures
    When the suite exercises SB-44
    Then native callers pass values through those definitions after native control flow and each is a candidate with its type arguments and dictionary bound by the source binder
    But an incompatible ABI, an unavailable implementation, a shared-cell schema and a mutable reference remain unadmitted

  @SB-45 @build
  Scenario: Parametric compiler bodies preserve generic product state
    Given declared Rust type parameters and compiler bodies with natural loops and product returns
    When the suite exercises SB-45
    Then compiler bodies reuse declared type-parameter readings and generic definitions and their dependencies bind explicitly across multiple instantiations and nested control-flow regions
    But generic drop effects and unresolved trait dictionary bodies remain typed residue

  @SB-12 @build
  Scenario: Shared mutable owners retain references instead of frozen contents
    Given Rc and Arc owners of RefCell and Cell, including two fields that may alias
    When the suite exercises SB-12
    Then owner transport and cloning lift over the allocation reference carriers
    But heap allocation, content reads and writes, owner counts and value equality stay unlifted
    And native roots reaching these reference carriers are refused individually

  @SB-13 @build
  Scenario: Long type names generate canonical declarations
    Given a structure field and recursive tree with long qualified type names
    When the suite exercises SB-13
    Then each wide field and long proof record breaks onto lines within the formatter's width
    But the pinned SDK formatter run is not part of this suite

  @SB-17 @build
  Scenario: An alias expands in its defining scope
    Given an alias of nested tuples whose element type has homonyms in other modules
    When the suite exercises SB-17
    Then its fields retain the original element type and alias type parameters retain their own binding
    But an alias of an unread interior-mutable type stays unlifted

  @SB-43 @build
  Scenario: Native transport reuses admitted source type models
    Given source-admitted semantic types nested in compiler parameters and containers
    When the suite exercises SB-43
    Then native lowering imports their closed readings after its primitive ABI rules
    But contents, synchronization, owner counts and pointer comparisons require their own admitted semantics

  @SB-47 @build
  Scenario: Compiler products preserve opaque fields without inventing their operations
    Given complete declared structs containing known fields and unavailable service values
    When native lowering composes their dependency views through SDK products
    Then known field access and update agree with executable Rust while retaining opaque payloads
    But opaque methods, incomplete shapes and unmodeled drop effects remain typed refusals

  @SB-49 @build
  Scenario: Parametric container dependencies share canonical product entries
    Given generic maps transported and read by source and compiler bodies
    When lowering binds their entry representation and dependency declarations
    Then actual SDK models elaborate and agree with executable Rust at distinct instantiations
    But unavailable key comparison evidence remains a typed refusal

  @SB-82 @build
  Scenario: Native generic bodies reuse source trait dictionaries
    Given an admitted source trait dictionary and compiler-qualified dispatch in a native body
    When the existing generic binder supplies each concrete implementation
    Then native calls and loop helpers retain that exact typed dictionary
    But unrelated traits and unavailable dictionary interfaces cannot supply a method

  @SB-64 @build
  Scenario: Source field identities constrain compiler value transport
    Given complete source views with abstract field carriers and actual compiler bodies
    When field projections and value transport constrain compiler locals and results
    Then signatures and lowering use the same source-bound type environment
    But conflicting identities and unknown operations or effects remain refused

  @SB-65 @build
  Scenario: Equal compiler types specialize existing source carrier frames
    Given complete source views with independently bound opaque fields
    When the compiler transports an identical resolved type between the fields
    Then the native signature and body share one specialized carrier frame
    But unrelated types and unsupported operations remain refused

  @SB-67 @build
  Scenario: Parametric source calls preserve native payload representations
    Given compiler-qualified standard calls over native words or abstract payloads
    When an existing source model only transports those payloads through callbacks
    Then a shared generic kernel imports that model through exact type bindings
    But arithmetic without a payload model and mutable schemas remain refused

  @SB-81 @build
  Scenario: Constructor function values reuse admitted enum schemas
    Given compiler function items naming tuple variants of admitted enums
    When a native dependency passes them to an existing higher-order model
    Then shared callable kernels construct those exact variants through the established aggregate lowering
    But unavailable schemas and incompatible carriers cannot acquire a callable meaning

  @SB-50 @build
  Scenario: Compiler constant operands reuse admitted source meanings
    Given source constant models with distinct target and module identities
    When native bodies read the constants through the shared dependency interface
    Then actual SDK results agree with executable Rust and bind the reached initializers
    But unavailable initializers and incompatible carriers remain typed refusals

  @SB-69 @build
  Scenario: Callbacks and native auxiliaries share complete declaration ordering
    Given compiler callbacks whose auxiliary bodies reference native definitions
    When source and native declarations are emitted and their declaration dependencies resolved
    Then function values and direct calls share one provider-before-consumer order
    And quoted content and indivisible mutual groups retain their existing behavior

  @SB-75 @build
  Scenario: Source-owned constant namespaces retain their declaring type
    Given closed inherent constants on two types with the same item name
    When native MIR refers to their source-owned values and an aggregate typed Self
    Then the existing source initializer kernels supply each owner's exact value
    But generic, trait and unresolved owner interfaces supply no model

  @SB-30 @build
  Scenario: Native proof digests bind their semantic context under a versioned scheme
    Given native translations whose callees and shared source change, and a register of legacy digests
    When the suite exercises SB-30
    Then each translation digest carries the current scheme, changes with its callee and with the shared context, and a legacy decision admits nothing and is kept as history

  @SB-31 @build
  Scenario: Native trials verify reachable obligations and never fabricate a function verdict
    Given declarations with transitive types, mutual groups and unrelated assertions, and a trial that fails without attribution
    When the suite exercises SB-31
    Then the trial keeps the reachable closure and the unattributed failure is an inconclusive error with no function verdict

  @SB-46 @build
  Scenario: Native proof reuse binds the reached model and original decision evidence
    Given exact proof declaration closures, pinned SDK assets and original versioned verdicts
    When the suite exercises SB-46
    Then unrelated changes preserve the original decision only for the same rooted proof identity
    But reached changes, missing or malformed identities and incompatible digest schemes cannot admit a stale proof

  @SB-73 @build
  Scenario: Computed compiler assertion outcomes preserve the original contract
    Given an exact original native question and a compiler body with arithmetic or bounds assertions
    When the suite exercises SB-73
    Then computed success and panic retain their tracked state and the alternate identity is separate
    But panic cannot fabricate an original return value or admit an incompatible replacement from a stored refusal

  @SB-74 @build
  Scenario: Native call outcomes preserve tracked state and control flow
    Given an exact native outcome callee interface and a caller that tracks mutable state
    When the suite exercises SB-74
    Then the call binds once, updates state on both exits, and continues only on success
    But normal-only callers and mismatched result interfaces cannot consume the alternate ABI

  @SB-76 @build
  Scenario: Direct compiler closure calls preserve the memory interface
    Given a compiler closure with an exact memory-threading definition and caller state
    When the suite exercises SB-76
    Then its call passes the current memory and binds the result and returned memory once
    But mismatched effect interfaces and unsupported returned-borrow memory combinations cannot be read as pure calls

  @SB-52 @build
  Scenario: Exact historical native decisions survive alternating contexts
    Given intact verifier records for one question under distinct dependency contexts
    When the suite exercises SB-52
    Then matching prior decisions retain their original status and observed axiom policy without rewriting history
    But incompatible, ambiguous or unverified contexts cannot admit a historical decision

  @SB-36 @build
  Scenario: Primitive unary integer operations preserve exact widths
    Given an exact primitive owner and signed or unsigned carrier
    When the suite exercises SB-36
    Then checked and wrapping negation, unsigned magnitude and signum use the width-derived model
    But mismatched owners, carriers and ambiguous target widths remain refused

  @SB-80 @build
  Scenario: Compiler primitive namespace identity remains exact
    Given a compiler-owned primitive path and a conflicting workspace reading
    When the suite exercises SB-80
    Then the builtin carrier and existing primitive kernels retain their identity
    But workspace lookalikes and inconsistent namespace owners cannot select the primitive kernel

  @SB-89 @build
  Scenario: Native proof roots reuse immutable indexed dependencies
    Given one complete lexical model with mutual groups and quoted Unicode
    When the suite exercises SB-89
    Then independent roots reuse the same dependency graph with exact retained bytes
    But missing roots and unrelated declarations cannot enter the proof closure

  @SB-86 @build
  Scenario: Combined declaration ordering preserves invalid graphs
    Given source and native declarations with mutual type groups or invalid cycles
    When the suite exercises SB-86
    Then complete groups precede consumers in valid graphs
    But cyclic or conflicting declarations remain unchanged for SDK diagnosis

  @SB-96 @build
  Scenario: Empty source kernels do not materialize payload state
    Given a zero-input source kernel with a nonordinary payload interface
    When the suite exercises SB-96
    Then an exact typed empty constructor is permitted
    But nonempty, ambiguous or input-bearing kernels cannot bypass the ordinary carrier checks

  @SB-62 @build
  Scenario: Reuse exact scoped packages for observed policy corrections
    Given a dependency-scoped native proof package and attributed SDK policy observations
    When the suite exercises SB-62
    Then only the observed policy fields change and every other input stays intact
    But mixed, conflicting or unattributed diagnostics do not authorize package reuse

  @SB-94 @build
  Scenario: Native proof batches reuse an immutable catalogue
    Given a catalogue with independent and dependent native proof candidates
    When the suite exercises SB-94
    Then only dependency-ready undecided candidates are selected from the shared model
    But refused or unproved dependencies cannot authorize a trial

  @SB-48 @build
  Scenario: Native place writes retain incoming carrier identity
    Given a nested compiler place update with a typed incoming value
    When the suite exercises SB-48
    Then the original carrier reaches the exact storage leaf
    But different opaque, signedness or width carriers cannot silently overwrite storage

  @SB-34 @build
  Scenario: Mathematical source integers retain native ABI identity
    Given compiler and source carriers with an exact Rust type identity
    When the suite exercises SB-34
    Then the admitted representation boundary preserves values and type identity
    But incompatible widths or container shapes are refused

  @SB-51 @build
  Scenario: Fixed-width signed values normalize through the shared codec
    Given compiler and source carriers with an exact Rust type identity
    When the suite exercises SB-51
    Then the admitted representation boundary preserves values and type identity
    But incompatible widths or container shapes are refused

  @SB-53 @build
  Scenario: Signed word decoding uses balanced SDK bit operations
    Given compiler and source carriers with an exact Rust type identity
    When the suite exercises SB-53
    Then the admitted representation boundary preserves values and type identity
    But incompatible widths or container shapes are refused

  @SB-54 @build
  Scenario: Structural integer boundaries preserve container shape
    Given compiler and source carriers with an exact Rust type identity
    When the suite exercises SB-54
    Then the admitted representation boundary preserves values and type identity
    But incompatible widths or container shapes are refused

  @SB-66 @build
  Scenario: Native singleton data fields use exact projection proofs
    Given a closed admitted data schema with exactly one constructor
    When the suite exercises SB-66
    Then compiler downcasts reuse typed projection kernels and constructor identity proofs
    But mismatched variants, open types and ambiguous schemas are refused

  @SB-70 @build
  Scenario: Native source imports reuse exact representation codecs
    Given an exact compiler call and admitted source interface
    When the suite exercises SB-70
    Then source semantics are reused through the shared typed boundary
    But incompatible, mutable or unadmitted interfaces remain refused

  @SB-71 @build
  Scenario: Primitive standard trait imports retain exact identity
    Given an exact compiler call and admitted source interface
    When the suite exercises SB-71
    Then source semantics are reused through the shared typed boundary
    But incompatible, mutable or unadmitted interfaces remain refused

  @SB-77 @build
  Scenario: Registry operator imports reuse lock-admitted source semantics
    Given an exact compiler call and admitted source interface
    When the suite exercises SB-77
    Then source semantics are reused through the shared typed boundary
    But incompatible, mutable or unadmitted interfaces remain refused

  @SB-72 @build
  Scenario: Source imports bind the captured compiler pointer width
    Given a captured compilation target and recorded compiler data layouts
    When the suite exercises SB-72
    Then pointer-sized source imports require a unique matching compiler layout
    But missing, ambiguous or incompatible native width contracts are refused

  @SB-60 @build
  Scenario: Imported model dependencies use declared type identities
    Given native imports over local algebraic and fixed Prelude values
    When the suite exercises SB-60
    Then actual type declarations establish dependency authority
    But terms, missing names and unrelated namespaces remain refused

  @SB-61 @build
  Scenario: Recursive call results remain in their typed evidence scope
    Given a recursive compiler region with a threaded call result
    When the suite exercises SB-61
    Then one evaluated call result is bound by a shared typed constructor
    And recursive obligations retain the corresponding lexical binder and path equality

  @SB-93 @build
  Scenario: Qualified workspace identities survive registry overlays
    Given a qualified parent reexport and an external glob in its consumer scope
    When the suite exercises SB-93
    Then the resolved declaration remains the exact type through nested carrier reads
    But an unknown qualified path or ambiguous bare glob name does not acquire that identity

  @SB-25 @build
  Scenario: Workspace MIR reads primitive IEEE formats without replacing declared types
    Given a compiler body over f32 or f64 and an exact workspace scope
    When the suite exercises SB-25
    Then the existing IEEE kernels read the primitive formats and their bit carriers
    But root declaration shadows and unrelated trait identities remain distinct

  @SB-26 @build
  Scenario: Fallible source returns preserve current mutable state
    Given direct writes through independent mutable parameters before an Option or Result propagation
    When the suite exercises SB-26
    Then failure and success return the states current on their respective paths
    And a direct named call with distinct whole mutable arguments rebinds both states before inspecting failure or success
    But unqualified mutable forwarding and escaping aliases remain refused

  @SB-29 @build
  Scenario: Locked numeric constructors retain word width and sign
    Given lock-admitted numeric carriers and explicit primitive word widths
    When the source or compiler constructor reads a supported word
    Then a bounded binary fold preserves unsigned magnitude and native signed meaning
    And a native rational constructor preserves the integer and denominator one
    But unsupported widths, unadmitted locks and foreign constructors remain refused

  @SC-01 @build
  Scenario: Local annotations share authoritative alias expansion
    Given aliases read from exact locked dependency archives and resolved workspace declarations
    When source bodies read those aliases in local and nested annotations
    Then they use the same bounded substitution as signatures and fields
    But generic parameters lexical shadows incompatible arity and unverified archives gain no alias reading

  @SB-83 @build
  Scenario: Compiler-library type schemas reuse their source declaration graph
    Given closed standard-library types in captured native MIR and the exact pinned Rust source archive
    When the existing declaration instancer imports their reachable schemas
    Then native construction and field reads retain the compiler-owned fields and carriers
    But incompatible, conditional and unbound schemas cannot acquire a model

  @SB-90 @build
  Scenario: Native record schemas precede source-only carrier fallbacks
    Given a closed compiler-owned record with a source carrier and no native constructor
    When the pinned declaration importer binds its native interface
    Then its constructor and field reads retain the authoritative declared field order
    And native models retain priority while ambiguous unbound and foreign schemas cannot acquire a native schema

  @SB-84 @build
  Scenario: Native calls reuse the pinned compiler-library body graph
    Given native calls into the exact compiler-library dependency graph
    When the existing library resolver instantiates reachable compiler bodies
    Then shared native definitions agree with Rust across record and primitive interfaces
    And discovered library assertion dependencies reach the isolated outcome qualification without replacing normal admission
    But altered identities and unavailable or incompatible bodies cannot supply a definition

  @SB-85 @build
  Scenario: Compiler optimization preserves borrowed library state before lifting
    Given compiler-library dependencies over closed native records
    When the pinned compiler optimizes their source-bound MIR graph
    Then native library calls preserve Rust return values and borrowed record updates
    But incompatible producer or interface bindings cannot supply semantics

  @SB-95 @build
  Scenario: Retained library captures supply native dependencies beyond core
    Given a compiler-owned alloc call absent from the preferred core graph
    When the retained Factory capture source and target bindings are exact
    Then its body is imported through the same native ABI and proof kernels
    But changed captures foreign owners and incompatible interfaces remain refused

  @SB-92 @build
  Scenario: Immutable compiler graphs reuse exact linkage queries
    Given repeated positive and negative linkage queries against one immutable compiler graph
    When their callee argument types and destination are unchanged
    Then name normalization and body inference run once for each complete cached query
    But changed query fields and distinct graph owners retain independent results

  @SB-91 @build
  Scenario: Imported compiler bodies close their record dependencies
    Given consumer and canonical paths for closed compiler record dependencies
    When an imported body introduces another closed compiler-owned record
    Then the strict schema importer retains exact identities and complete declarations
    But foreign ambiguous and unbound schemas remain refused

  @SB-97 @build
  Scenario: Compiler normalization preserves admitted caller interfaces
    Given a native dependency whose generic argument contains an admitted caller type
    When compiler declarations normalize that argument to a library-local path
    Then the imported body retains the same argument result and mutable state readings
    But unknown foreign types and conflicting readings remain refused

  @SB-98 @build
  Scenario: Imported returned borrows retain their backward interface
    Given a compiler-owned dependency that returns a mutable borrow
    When its exact body admits both native forward and backward kernels
    Then a write through the returned borrow updates the caller original state
    But incompatible ABIs and unadmitted memory and panic borrowed interfaces remain refused


  @SB-99 @build
  Scenario: Imported generic bodies dispatch to admitted consumer implementations
    Given a compiler-owned generic wrapper that calls a concrete consumer trait implementation
    When the source identity resolver selects one registered implementation
    Then the imported body reuses that implementation through its admitted native interface
    But foreign ambiguous and incompatible identities remain refused

@SC-08 @build
  Scenario: A primitive receiver selects its compiler-owned implementation
    Given a qualified standard trait call whose receiver is a primitive
    When the target-matched compiler graph binds its concrete implementation
    Then UORust can present the implementation to the ordinary SDK trial
    But an unrelated trait with the same method name cannot use that implementation

@SC-02 @build
  Scenario: Compiler constants retain their complete dependency capture
    Given an exact Factory core capture containing constants absent from the preferred graph
    When a closed query names a source-verified unconditional constant provider
    Then its body and dependencies use the existing native kernels in their owning graph
    But foreign overridable mismatched-target and changed-capture bindings remain refused

@SC-12 @build
  Scenario: A dependency is owned by the standard library
    Given a qualified call whose body is in the pinned std compiler capture
    When its earlier compiler providers cannot supply the call
    Then the native projector can select its source-bound std body
    But a foreign owner cannot borrow that body

@SC-07 @build
  Scenario: An SDK refusal selects a different compiler model
    Given a native translation with a pinned alternative compiler body
    When the SDK refuses the current model at its exact input binding
    Then the alternative with the same native interface has its own SDK trial
    But a refusal from a different model cannot select the alternative

@SC-13 @build
  Scenario: A compiler body reads an independent field beside a foreign value
    Given a borrowed structure with a registry dependency field and a boolean field
    When its compiler body selects the boolean field
    Then native verification can admit the getter with the foreign field carried abstractly
    But a method requiring unmodeled foreign behavior keeps its foreign refusal
