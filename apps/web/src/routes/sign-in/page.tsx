import { newPasswordSchema } from "@fileso/contracts";
import { useQuery } from "@tanstack/react-query";
import { describe } from "@web/api/client";
import { queryClient } from "@web/api/queries";
import { fetchSetup, register, signIn } from "@web/api/routes/auth";
import { setToken } from "@web/auth/token";
import Button from "@web/components/Button/Button";
import { FormError } from "@web/components/Dialog/ConfirmDialog";
import { Logo } from "@web/components/Icon/Logo";
import { PageTitle } from "@web/components/Layout/PageTitle";
import path from "@web/routes/path";
import { type FC, type FormEvent, type InputHTMLAttributes, useState } from "react";
import { useLocation, useNavigate } from "react-router-dom";

/** Signs in, or creates the first account on a new server. */
const SignInPage: FC = () => {
  const setup = useQuery({ queryKey: ["setup"], queryFn: fetchSetup });
  const navigate = useNavigate();
  const { pathname } = useLocation();
  const [error, setError] = useState<string | null>(null);
  const [isBusy, setBusy] = useState(false);
  const isNew = setup.data?.needsSetup ?? false;

  const submit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const form = new FormData(event.currentTarget);
    const text = (name: string) => String(form.get(name) ?? "");
    const username = text("username").trim();
    const password = text("password");
    const checked = newPasswordSchema.safeParse(password);
    if (isNew && !checked.success) {
      setError(checked.error.issues[0]?.message ?? "Choose another password.");
      return;
    }
    if (isNew && password !== text("repeated")) {
      setError("The two passwords are different.");
      return;
    }
    setError(null);
    setBusy(true);
    try {
      const { token } = isNew
        ? await register({ username, password, setupToken: text("setupToken").trim() })
        : await signIn(username, password);
      queryClient.clear();
      setToken(token);
      if (pathname === path.signIn) navigate(path.home, { replace: true });
    } catch (caught) {
      setError(describe(caught));
      setBusy(false);
    }
  };

  const title = isNew ? "Set Up Fileso" : "Sign In";
  return (
    <main className="flex min-h-dvh items-center justify-center p-4">
      <PageTitle page={title} />
      <form className="w-full max-w-sm rounded-3xl bg-panel p-7" onSubmit={submit}>
        <div className="mb-5 flex items-center gap-2.5">
          <Logo size={36} />
          <h1 className="page-title">{title}</h1>
        </div>
        {isNew && (
          <>
            <p className="hint mb-4">
              Create the account that owns this server. The setup token is in the server's log or
              its configuration.
            </p>
            <Field label="Setup Token" name="setupToken" autoComplete="off" />
          </>
        )}
        <Field label="User Name" name="username" autoComplete="username" autoCapitalize="none" />
        <Field
          label="Password"
          name="password"
          type="password"
          autoComplete={isNew ? "new-password" : "current-password"}
        />
        {isNew && (
          <Field
            label="Password Again"
            name="repeated"
            type="password"
            autoComplete="new-password"
          />
        )}
        <Button type="submit" variant="main" className="mt-2 h-11 w-full" disabled={isBusy}>
          {isBusy ? "One Moment" : title}
        </Button>
        <FormError message={error ?? (setup.error ? describe(setup.error) : null)} />
      </form>
    </main>
  );
};

type FieldProps = { label: string } & InputHTMLAttributes<HTMLInputElement>;

const Field: FC<FieldProps> = ({ label, ...input }) => (
  <label className="mb-3 block">
    <span className="field-label">{label}</span>
    <input required className="field" {...input} />
  </label>
);

export default SignInPage;
