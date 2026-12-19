import SwiftUI

/// The Filters list: each Filter with its Query and how many Open Tasks it matches, opening on
/// tap and ordered by dragging; swiping a row edits or Deletes it (`FilterMenu`: its context
/// menu too). An empty list offers to create one.
struct FiltersList: View {
    @Environment(TasksModel.self) private var model
    @Environment(TasksWindow.self) private var window

    var body: some View {
        if model.filters.isEmpty {
            ContentUnavailableView {
                Label("Filters", systemImage: "line.3.horizontal.decrease")
            } description: {
                Text("No Filters yet.")
            } actions: {
                Button("New Filter", action: window.newFilter)
            }
        } else {
            List {
                ForEach(model.filters) { filter in
                    NavigationLink(value: filter.id) { FilterRow(filter: filter) }
                        .themedRows()
                        .swipeActions(edge: .trailing) {
                            SwipeAction("Delete", systemImage: "trash", role: .destructive) {
                                window.confirmDeleting(filter)
                            }
                            SwipeAction("Edit", systemImage: "pencil") { window.edit(filter) }
                        }
                        .contextMenu { FilterMenu(filter: filter) }
                }
                .onMove { model.moveFilters(from: $0, to: $1) }
            }
            .listStyle(.plain)
            .pullDownOpensCommandMenu()
        }
    }
}

/// The context menu of a Filter's row, in the sidebar and in the Filters list.
struct FilterMenu: View {
    @Environment(TasksWindow.self) private var window
    let filter: Filter

    var body: some View {
        Button("New Filter…", systemImage: "plus", action: window.newFilter)
        Button("Edit", systemImage: "pencil") { window.edit(filter) }
        Button("Delete", systemImage: "trash", role: .destructive) { window.confirmDeleting(filter) }.tint(.red)
    }
}

extension View {
    /// The Filter sheet (new, or editing) and the Delete confirmation, for `window.filterRequest`.
    /// Once, over the whole window, so that every entry point shows the same sheet.
    func filterRequests() -> some View { modifier(FilterRequests()) }
}

private struct FilterRequests: ViewModifier {
    @Environment(TasksModel.self) private var model
    @Environment(TasksWindow.self) private var window

    private var sheet: Binding<FilterRequest?> {
        Binding(
            get: {
                switch window.filterRequest {
                case .new, .edit: window.filterRequest
                default: nil
                }
            },
            set: { if $0 == nil { window.closeFilterRequest() } })
    }

    private var deleting: Filter? {
        if case .delete(let filter) = window.filterRequest { filter } else { nil }
    }

    func body(content: Content) -> some View {
        content
            .sheet(item: sheet) { request in
                Group {
                    if case .edit(let filter) = request { FilterSheet(editing: filter) } else { FilterSheet() }
                }
                .themed()
            }
            .confirmationDialog(
                "Delete “\(deleting?.title ?? "")”?",
                isPresented: Binding(get: { deleting != nil }, set: { if !$0 { window.closeFilterRequest() } }),
                titleVisibility: .visible, presenting: deleting
            ) { filter in
                Button("Delete", role: .destructive) { model.deleteFilter(filter.id) }
                Button("Cancel", role: .cancel) {}
            }
    }
}

/// A Filter's Title, its Query (or why it can't be read), and the count of Open Tasks it matches.
private struct FilterRow: View {
    let filter: Filter

    var body: some View {
        HStack {
            VStack(alignment: .leading, spacing: 2) {
                Text(filter.title)
                if let error = filter.error {
                    Label(error, systemImage: "exclamationmark.triangle")
                        .font(.subheadline)
                        .foregroundStyle(.red)
                        .lineLimit(1)
                } else {
                    Text(filter.query)
                        .font(.subheadline)
                        .foregroundStyle(.secondary)
                        .lineLimit(1)
                }
            }
            Spacer()
            if filter.error == nil {
                Text(filter.matches, format: .number)
                    .monospacedDigit()
                    .foregroundStyle(.secondary)
                    .accessibilityLabel("\(filter.matches) Open Tasks")
            }
        }
    }
}

/// Asks for a Title, a Query and a Group by: adds the Filter at the end of the Filters list, or,
/// given one, changes it. A Query that can't be read, or a Group by that isn't a list of existing
/// Tags, shows why, inline, and can't be saved.
struct FilterSheet: View {
    @Environment(TasksModel.self) private var model
    @Environment(TasksWindow.self) private var window
    @Environment(\.dismiss) private var dismiss
    private let editing: Filter?
    @State private var title: String
    @State private var query: String
    @State private var groupBy: String

    init(editing: Filter? = nil) {
        self.editing = editing
        _title = State(initialValue: editing?.title ?? "")
        _query = State(initialValue: editing?.query ?? "")
        _groupBy = State(initialValue: editing?.groupBy.map { "@\($0)" }.joined(separator: " ") ?? "")
    }

    private var check: QueryCheck { model.checkQuery(query) }
    private var groupByProblem: String? { model.checkGroupBy(groupBy) }
    private var canSave: Bool {
        !title.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty && check.problem == nil
            && groupByProblem == nil
    }

    var body: some View {
        NavigationStack {
            Form {
                TextField("Title", text: $title)
                    .accessibilityIdentifier("filter-title")
                    .themedRows()
                Section {
                    TextField("Query", text: $query, prompt: Text(verbatim: "@work & !@in-review"))
                        .autocorrectionDisabled()
                        #if os(iOS)
                            .textInputAutocapitalization(.never)
                        #endif
                        .onChange(of: query) {
                            let typed = TasksModel.allowedQueryText(query)
                            if typed != query { query = typed }
                        }
                        .onSubmit(save)
                        .accessibilityIdentifier("filter-query")
                    ForEach(model.suggestQueryTags(query), id: \.self) { tag in
                        Button {
                            query = TasksModel.completingQuery(query, with: tag)
                        } label: {
                            Label(tag, systemImage: "tag")
                                .foregroundStyle(model.tagEntry(tag).style(default: .primary))
                        }
                    }
                } footer: {
                    queryNotes
                }
                .themedRows()
                Section {
                    Group {
                        TextField("Group by", text: $groupBy, prompt: Text(verbatim: "@work @private"))
                            .autocorrectionDisabled()
                            #if os(iOS)
                                .textInputAutocapitalization(.never)
                            #endif
                            .onSubmit(save)
                            .accessibilityIdentifier("filter-group-by")
                        ForEach(model.suggestGroupByTags(groupBy), id: \.self) { tag in
                            Button {
                                groupBy = TasksModel.completingQuery(groupBy, with: tag)
                            } label: {
                                Label(tag, systemImage: "tag")
                                    .foregroundStyle(model.tagEntry(tag).style(default: .primary))
                            }
                        }
                    }
                    .themedRows()
                } footer: {
                    if let problem = groupByProblem {
                        Text(problem)
                            .foregroundStyle(.red)
                            .accessibilityIdentifier("filter-group-by-error")
                    }
                }
            }
            .formStyle(.grouped)
            .navigationTitle(editing == nil ? "New Filter" : "Edit Filter")
            #if os(iOS)
                .navigationBarTitleDisplayMode(.inline)
            #endif
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button(editing == nil ? "Add" : "Save", action: save).disabled(!canSave)
                }
            }
        }
        #if os(macOS)
            .frame(minWidth: 360)
        #endif
        .presentationDetents([.medium, .large])
    }

    /// Why the Query can't be saved, or which of its Tags don't exist (which doesn't stop saving).
    @ViewBuilder private var queryNotes: some View {
        let check = check
        if let problem = check.problem, !query.isEmpty {
            Text(problem.message)
                .foregroundStyle(.red)
                .accessibilityIdentifier("filter-query-error")
        } else if !check.unknown.isEmpty {
            Text("Unknown: " + check.unknown.map { "@\($0)" }.joined(separator: ", "))
                .foregroundStyle(.orange)
                .accessibilityIdentifier("filter-query-unknown")
        }
    }

    private func save() {
        guard canSave else { return }
        let saved =
            if let editing {
                model.editFilter(editing.id, title: title, query: query, groupBy: groupBy)
            } else {
                window.addFilter(title: title, query: query, groupBy: groupBy)
            }
        if saved { dismiss() }
    }
}
