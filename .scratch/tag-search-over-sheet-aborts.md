# Tag picker search aborts the app when opened over a sheet (iOS)

Status: needs-triage

`testTagsArePickedInTheirOwnSheet` fails on the iPhone 15 Pro simulator (iOS 27): tapping "Search or create" in the Tag picker opened from a Task's sheet ends the app. The log shows a UIKit assertion in `-[SwiftUISearchController _setInlineSearchAccessoryEnabled:]` (UISearchController.m:4446), via `_presentationTransitionWithSearchBarNotHostedByNavBarWillBegin`.

- Since 8b27d36 ("Tag picker uses the native search bar"), which removed the iOS plain-field workaround whose comment named exactly this abort.
- The same picker over the list (quick Tags from a row) searches fine (`testATagCreatedInTheQuickPickerIsAdded`). From a Subtask row in a Parent's sheet it is over a sheet again, so quick Tags there are affected too.
- Tried `placement: .navigationBarDrawer(displayMode: .always)`: no abort, but the keyboard didn't come up in the test; not pursued.

Decide: restore the plain field on iOS, or find a native-search placement that survives a sheet over a sheet.
