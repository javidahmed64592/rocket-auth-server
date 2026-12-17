import { type SubmitEvent, useEffect, useState } from "react";
import { useNavigate, useSearchParams } from "react-router-dom";

import CentredPage from "@/components/CentredPage";
import LoginForm from "@/components/LoginForm";
import PopupNotification from "@/components/PopupNotification";
import { login } from "@/lib/api";
import { isSafeRedirect } from "@/lib/redirect";
import type { NotificationType } from "@/types/types";

const AUTH_COOKIE_DOMAIN = import.meta.env.VITE_AUTH_COOKIE_DOMAIN;
if (!AUTH_COOKIE_DOMAIN) {
  throw new Error("VITE_AUTH_COOKIE_DOMAIN must be set at build time");
}

export default function Login() {
  const navigate = useNavigate();
  const [searchParams] = useSearchParams();
  const redirect = searchParams.get("redirect");

  const safe = isSafeRedirect(redirect, AUTH_COOKIE_DOMAIN);

  useEffect(() => {
    if (!safe) navigate("/error");
  }, [safe, navigate]);

  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [submitting, setSubmitting] = useState(false);
  const [notification, setNotification] = useState<NotificationType>({
    open: false,
    message: "",
    severity: "success",
  });

  function showError(message: string) {
    setNotification({ open: true, message, severity: "error" });
  }

  function closeNotification() {
    setNotification((n) => ({ ...n, open: false }));
  }

  async function handleSubmit(e: SubmitEvent<HTMLFormElement>) {
    e.preventDefault();
    if (!safe) return;
    setSubmitting(true);
    try {
      if (await login(username, password)) {
        setNotification({
          open: true,
          message: "Login successful!",
          severity: "success",
        });
        window.location.href = redirect;
      } else {
        showError("Invalid username or password!");
      }
    } catch {
      showError("Couldn't reach the server!");
    } finally {
      setSubmitting(false);
    }
  }

  return (
    safe && (
      <CentredPage>
        <LoginForm
          username={username}
          setUsername={setUsername}
          password={password}
          setPassword={setPassword}
          submitting={submitting}
          handleSubmit={handleSubmit}
        />
        <PopupNotification
          notification={notification}
          onClose={closeNotification}
        />
      </CentredPage>
    )
  );
}
