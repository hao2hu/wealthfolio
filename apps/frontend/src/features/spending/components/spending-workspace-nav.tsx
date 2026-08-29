import { cn } from "@/lib/utils";
import { Icons } from "@wealthfolio/ui";
import { NavLink } from "react-router-dom";

const workspaceItems = [
  { to: "/spending", label: "Overview", icon: Icons.Dashboard, end: true },
  {
    to: "/spending/transactions",
    label: "Transactions",
    icon: Icons.ReceiptText,
    end: false,
  },
  { to: "/spending/accounts", label: "Accounts", icon: Icons.Wallet, end: false },
  { to: "/spending/calendar", label: "Calendar", icon: Icons.Calendar, end: false },
  { to: "/spending/insights", label: "Insights", icon: Icons.Insight, end: false },
] as const;

export function SpendingWorkspaceNav() {
  return (
    <nav
      aria-label="Spending workspace"
      className="overflow-x-auto pb-1 [scrollbar-width:none] [&::-webkit-scrollbar]:hidden"
    >
      <div className="bg-muted/60 inline-flex min-w-max items-center gap-0.5 rounded-full p-1 sm:gap-1">
        {workspaceItems.map(({ to, label, icon: Icon, end }) => (
          <NavLink
            key={to}
            to={to}
            end={end}
            className={({ isActive }) =>
              cn(
                "text-muted-foreground inline-flex h-8 items-center gap-1.5 rounded-full px-1.5 text-[11px] font-medium transition-colors sm:px-3 sm:text-xs",
                isActive && "bg-background text-foreground shadow-sm",
              )
            }
          >
            <Icon className="hidden size-3.5 sm:block" aria-hidden="true" />
            {label}
          </NavLink>
        ))}
      </div>
    </nav>
  );
}
