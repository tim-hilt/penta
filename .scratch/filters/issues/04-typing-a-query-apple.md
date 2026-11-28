# 04: Typing a Query (Apple)

Spec: .scratch/filters/spec.md
**ADRs:** ADR-0023, ADR-0024

**What to build:** While typing a Query, `@` suggests Tags from the Tags as Quick Add does. Uppercase letters become lowercase and characters a Tag can't hold are refused as typed, outside the operators, parentheses and spaces. A Tag the Query names that isn't known is marked as unknown, but the Filter can still be saved. Deleting a Tag leaves Queries naming it as they are.

**Blocked by:** 02

**Status:** done

- [x] Tasks store, tested: checking a Query text returns its parse error or the unknown Tags it names, without saving
- [x] Tasks store, tested: Delete a Tag leaves every Filter's Query unchanged
- [x] Tag suggestions reuse the existing Tag suggestion lookup
- [x] Apple: the Query field suggests Tags after `@`, applies the input rules and marks unknown Tags
- [x] Model tests cover suggestions and unknown Tags
