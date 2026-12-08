import SwiftUI

extension Pair: Identifiable {
    public var id: String { from }
}

struct AutoreplaceView: View {
    @Environment(AppModel.self) private var model
    @State private var pairs: [Pair] = []
    @State private var from = ""
    @State private var to = ""
    @State private var selection = Set<String>()
    @State private var error: String?

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            Text("Сокращение заменяется текстом, когда слово закончено.").foregroundStyle(.secondary)
            HStack {
                TextField("Сокращение", text: $from)
                TextField("Замена", text: $to).onSubmit(add)
                Button("Добавить", action: add).disabled(from.isEmpty || to.isEmpty)
            }
            Table(pairs, selection: $selection) {
                TableColumn("Сокращение", value: \.from)
                TableColumn("Замена", value: \.to)
            }
            .onDeleteCommand(perform: remove)
            .overlay {
                if pairs.isEmpty { Text("Автозамен нет").foregroundStyle(.secondary) }
            }
            HStack {
                Button("Удалить", action: remove).disabled(selection.isEmpty)
                Spacer()
                Text("Всего: \(pairs.count)").foregroundStyle(.secondary)
            }
            if let error { ErrorText(error) }
        }
        .padding(20)
        .onAppear(perform: reload)
    }

    /// Keeps the error of the edit that triggered the reload unless the read fails too.
    private func reload() {
        if let e = failure({ pairs = try model.core.autoreplace() }) { error = e }
    }

    private func add() {
        guard !from.isEmpty, !to.isEmpty else { return }
        error = failure { try model.core.setAutoreplace(from: from, to: to) }
        if error == nil {
            from = ""
            to = ""
        }
        reload()
    }

    private func remove() {
        error = failure { for f in selection { try model.core.removeAutoreplace(from: f) } }
        selection = []
        reload()
    }
}
