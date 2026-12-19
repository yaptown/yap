import SwiftUI

@Observable @MainActor final class AuthSheet {
    enum Tab: Hashable { case signIn, signUp }
    var isPresented = false
    var tab: Tab = .signIn
    func present(tab: Tab) { self.tab = tab; isPresented = true }
}

/// Plain fields on the sheet, no form rows; the submit button rides above the keyboard.
struct SignInView: View {
    @Environment(AuthStore.self) private var auth
    @Environment(AuthSheet.self) private var sheet
    @Environment(\.dismiss) private var dismiss
    @Environment(\.dynamicTypeSize) private var typeSize
    @State private var email = ""
    @State private var password = ""
    @FocusState private var focus: Field?
    private enum Field { case email, password }
    private let copy = account_copy()
    private var canSubmit: Bool { !auth.busy && !email.isEmpty && !password.isEmpty }

    var body: some View {
        @Bindable var sheet = sheet
        NavigationStack {
            ScrollView {
                VStack(alignment: .leading, spacing: 12) {
                    HStack(spacing: 10) {
                        if !typeSize.isAccessibilitySize {
                            Image("balloon").resizable().scaledToFit().frame(width: 76).accessibilityHidden(true)
                        }
                        VStack(alignment: .leading, spacing: 4) {
                            Text(copy.dialog_title).font(.title3.bold()).accessibilityAddTraits(.isHeader)
                            Text(copy.dialog_description).font(.subheadline).foregroundStyle(Color.yapMuted)
                        }
                    }
                    Picker(copy.dialog_title, selection: $sheet.tab) {
                        Text(copy.sign_in_tab).tag(AuthSheet.Tab.signIn)
                        Text(copy.sign_up_tab).tag(AuthSheet.Tab.signUp)
                    }.pickerStyle(.segmented)

                    VStack(alignment: .leading, spacing: 6) {
                        Text(copy.email_label).font(.subheadline.bold()).accessibilityHidden(true)
                        TextField(copy.email_label, text: $email, prompt: Text(""))
                            .textContentType(.emailAddress)
                            .keyboardType(.emailAddress).textInputAutocapitalization(.never).autocorrectionDisabled()
                            .focused($focus, equals: .email).submitLabel(.next).onSubmit { focus = .password }
                            .modifier(FieldSurface(focused: focus == .email))
                    }
                    VStack(alignment: .leading, spacing: 6) {
                        ViewThatFits(in: .horizontal) {
                            HStack(alignment: .firstTextBaseline) {
                                passwordLabel
                                Spacer()
                                recoveryLink
                            }
                            VStack(alignment: .leading, spacing: 4) {
                                passwordLabel
                                recoveryLink
                            }
                        }
                        SecureField(copy.password_label, text: $password, prompt: Text(""))
                            .textContentType(sheet.tab == .signUp ? .newPassword : .password)
                            .focused($focus, equals: .password).submitLabel(.go).onSubmit(submit)
                            .modifier(FieldSurface(focused: focus == .password))
                    }
                    if let error = auth.error {
                        Text(error).font(.subheadline).foregroundStyle(Color.yapNegativeForeground)
                    }
                }
                .disabled(auth.busy)
                .frame(maxWidth: 460)
                .padding(.horizontal, 20).padding(.vertical, 8)
                .frame(maxWidth: .infinity)
            }
            .scrollDismissesKeyboard(.interactively)
            .bottomBar {
                Button(action: submit) {
                    HStack(spacing: 8) {
                        if auth.busy { ProgressView().tint(Color.yapText) }
                        Text(buttonLabel).fontWeight(.bold)
                        if !auth.busy { Image(systemName: "arrow.right").accessibilityHidden(true) }
                    }.frame(maxWidth: .infinity)
                }
                .buttonStyle(.borderedProminent).controlSize(.large)
                .foregroundStyle(canSubmit ? Color.yapOnAccent : Color.yapText)
                .disabled(!canSubmit)
                .frame(maxWidth: 460)
                .padding(.horizontal, 20).padding(.vertical, 8)
            }
            .navigationBarTitleDisplayMode(.inline)
            .toolbar { ToolbarItem(placement: .cancellationAction) { Button(L("common-close"), systemImage: "xmark") { dismiss() }.labelStyle(.iconOnly).foregroundStyle(Color.yapAccent) } }
        }
        .onAppear { auth.error = nil; focus = .email }
        .onDisappear { email = ""; password = ""; auth.error = nil }
    }
    private var passwordLabel: some View {
        Text(copy.password_label).font(.subheadline.bold()).accessibilityHidden(true)
    }
    @ViewBuilder private var recoveryLink: some View {
        if sheet.tab == .signIn {
            Link(copy.forgot_password, destination: URL(string: "https://yap.town/forgot-password")!)
                .font(.footnote.weight(.medium)).underline()
        }
    }
    private func submit() {
        guard canSubmit else { return }
        Task {
            let address = email.trimmingCharacters(in: .whitespacesAndNewlines)
            if sheet.tab == .signUp { await auth.signUp(email: address, password: password) }
            else { await auth.signIn(email: address, password: password) }
            if auth.error == nil { dismiss() }
        }
    }
    private var buttonLabel: String {
        if sheet.tab == .signUp { auth.busy ? copy.signing_up_button : copy.sign_up_button }
        else { auth.busy ? copy.signing_in_button : copy.sign_in_button }
    }
}

private struct FieldSurface: ViewModifier {
    let focused: Bool
    func body(content: Content) -> some View {
        let shape = RoundedRectangle(cornerRadius: 12, style: .continuous)
        content.padding(.horizontal, 14).frame(minHeight: 46)
            .background(Color.yapMutedSurface.opacity(0.7), in: shape)
            .overlay(shape.strokeBorder(focused ? Color.yapAccent : Color.yapMuted.opacity(0.25),
                                        lineWidth: focused ? 2 : 1).allowsHitTesting(false))
    }
}
