import { Toaster as SonnerToaster } from "sonner"
import { AlertCircle, CheckCircle2, Info, AlertTriangle } from "lucide-react"

// Default Toaster component
export function Toaster() {
  return (
    <SonnerToaster
      className="!rounded-xl !border !border-primary/30 !bg-background !text-foreground"
      richColors
      expand
    />
  )
}

// Predefined toast variants for institutional web3 theme
import { toast as sonnerToast } from "sonner"

// Success toast
export function toastSuccess(message: string, options?: { description?: string; id?: string }) {
  return sonnerToast.success(message, {
    ...options,
    icon: <CheckCircle2 className="h-4 w-4 text-green-500" />,
    className: "!bg-green-500/10 !border-green-500/30 !text-green-400",
  })
}

// Error toast
export function toastError(message: string, options?: { description?: string; id?: string }) {
  return sonnerToast.error(message, {
    ...options,
    icon: <AlertCircle className="h-4 w-4 text-red-500" />,
    className: "!bg-red-500/10 !border-red-500/30 !text-red-400",
  })
}

// Warning toast
export function toastWarning(message: string, options?: { description?: string; id?: string }) {
  return sonnerToast.warning(message, {
    ...options,
    icon: <AlertTriangle className="h-4 w-4 text-yellow-500" />,
    className: "!bg-yellow-500/10 !border-yellow-500/30 !text-yellow-400",
  })
}

// Info toast
export function toastInfo(message: string, options?: { description?: string; id?: string }) {
  return sonnerToast(message, {
    ...options,
    icon: <Info className="h-4 w-4 text-blue-500" />,
    className: "!bg-blue-500/10 !border-blue-500/30 !text-blue-400",
  })
}

// Loading toast
export function toastLoading(message: string, options?: { description?: string; id?: string }) {
  return sonnerToast.loading(message, {
    ...options,
    className: "!bg-primary/10 !border-primary/30",
  })
}
