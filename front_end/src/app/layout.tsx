import type { Metadata } from "next";
import "./globals.css";
import { AuthProvider } from "../context/AuthContext";
import { LibroProvider } from "../context/LibroContext";
import AppShell from "../components/layout/AppShell";

export const metadata: Metadata = {
  title: "Cuentas Claras - Billetera Local Offline",
  description: "Gestión local y transparente de finanzas personales sin servidores",
};

export default function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <html lang="es">
      <body>
        <AuthProvider>
          <LibroProvider>
            <AppShell>{children}</AppShell>
          </LibroProvider>
        </AuthProvider>
      </body>
    </html>
  );
}
