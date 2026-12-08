import SwiftUI

struct ExceptionsView: View {
    @Environment(AppModel.self) private var model
    @State private var words: [String] = []
    @State private var query = ""
    @State private var newWord = ""
    @State private var selection = Set<String>()
    @State private var error: String?

    private var filtered: [String] {
        query.isEmpty ? words : words.filter { $0.localizedCaseInsensitiveContains(query) }
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            Text("Слова, которые Tab Switcher никогда не исправляет.").foregroundStyle(.secondary)
            HStack {
                TextField("Новое слово", text: $newWord).onSubmit(add)
                Button("Добавить", action: add).disabled(newWord.trimmingCharacters(in: .whitespaces).isEmpty)
            }
            TextField("Поиск", text: $query)
            List(filtered, id: \.self, selection: $selection) { Text($0) }
                .onDeleteCommand(perform: remove)
                .overlay {
                    if filtered.isEmpty {
                        Text(words.isEmpty ? "Исключений нет" : "Ничего не найдено").foregroundStyle(.secondary)
                    }
                }
            HStack {
                Button("Удалить", action: remove).disabled(selection.isEmpty)
                Spacer()
                Text("Всего: \(words.count)").foregroundStyle(.secondary)
            }
            if let error { ErrorText(error) }
        }
        .padding(20)
        .onAppear(perform: reload)
    }

    /// Keeps the error of the edit that triggered the reload unless the read fails too.
    private func reload() {
        if let e = failure({ words = try model.core.exceptions() }) { error = e }
    }

    private func add() {
        let word = newWord.trimmingCharacters(in: .whitespaces)
        guard !word.isEmpty else { return }
        error = failure { try model.core.addException(word: word) }
        if error == nil { newWord = "" }
        reload()
    }

    private func remove() {
        error = failure { for w in selection { try model.core.removeException(word: w) } }
        selection = []
        reload()
    }
}
