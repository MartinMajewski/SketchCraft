# Specification Quality Checklist: Ribbon menu structure and content rules

**Purpose**: Validate specification completeness and quality before proceeding to planning
**Created**: 2026-12-10
**Feature**: [spec.md](../spec.md)

## Content Quality

- [x] No implementation details (languages, frameworks, APIs)
- [x] Focused on user value and business needs
- [x] Written for non-technical stakeholders
- [x] All mandatory sections completed

## Requirement Completeness

- [x] No [NEEDS CLARIFICATION] markers remain
- [x] Requirements are testable and unambiguous
- [x] Success criteria are measurable
- [x] Success criteria are technology-agnostic (no implementation details)
- [x] All acceptance scenarios are defined
- [x] Edge cases are identified
- [x] Scope is clearly bounded
- [x] Dependencies and assumptions identified

## Feature Readiness

- [x] All functional requirements have clear acceptance criteria
- [x] User scenarios cover primary flows
- [x] Feature meets measurable outcomes defined in Success Criteria
- [x] No implementation details leak into specification

## Notes

- Revision 2 (user direction): a workspace button (Sketching, Exporting); two Sketch-workspace tabs, Sketch (Create, Modify, Constrain, Align) and Analyse (Measure, Check); export moved to its own workspace; floating card layout (FR-013–FR-019).
- Self-check on revision 2 found two problems, both fixed:
  - Create (20 commands) and Constrain (17) broke the 16-command group limit. The limit is now 24, and the group menu needs sub-headings above 8.
  - "Place Next To", "Pattern Along Path", "Minimum Feature Size" and "Convert to Paths" broke the 1–2-word label rule. The rule is now 1–3 words.
- Interpretations recorded as assumptions, not clarification markers:
  - "neighbouring" is read as Place Next To;
  - Engraving stays hidden until it is specced;
  - the Select and Construction buttons leave the ribbon;
  - grouping and ordering go to the layers panel.
- The UI regions named in the spec (properties panel, page strip, layers panel, app menu, cards) are product concepts, not implementation details.
- Revision 3 (user direction):
  - Analyse tools show their own content in the properties panel (FR-016–FR-018). A later spec decides the effect on findings.
  - Two selection functions are added: selection with no tool active, and selection as a tool step (FR-013–FR-015).
  - The text is rewritten in ASD-STE100.
- Revision 4: The user answered the two open questions.
  - The first Sketch group is now "Draw", and helper lines are now "Helper Geometry".
  - Tree groups are in the layers panel (FR-036, FR-037). A geometric relation tool is a later option and must not use the label "Group" (FR-038).
  - No markers remain.
- Revision 5: The user defined "hide" and "deactivate". Hide is visual only. Deactivate excludes the elements from all processes (FR-039, two new terms).
- Revision 6 (user direction):
  - The user confirmed that a deactivated element stays visible with a dimmed look.
  - "Geometric relation" moved from the hide/deactivate item to the "group" item. It replaces the ambiguous meaning of "group" and is a proposed tool for later discussion.
  - FR-038 and FR-039 are in number order again.
- Revision 7 (user decision): A set of ribbon commands is now a "category" (for example Draw, Modify). "Group" has one meaning only: a tree group in the layers panel.
- Revision 8 (after /speckit.analyze): The user approved revision 8.
  - New section "Deferred to later specifications". It lists the parts of FR-008, FR-015, FR-017, FR-018, FR-037, FR-039, three edge cases and the US8 trigger that later specifications deliver.
  - The user decided to keep "Align" as the name of the category and of the command.
