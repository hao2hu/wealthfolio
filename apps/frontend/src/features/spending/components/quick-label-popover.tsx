import { useState } from "react";

import {
  Command,
  CommandEmpty,
  CommandGroup,
  CommandInput,
  CommandItem,
  CommandList,
  CommandSeparator,
  Icons,
  Popover,
  PopoverContent,
  PopoverTrigger,
} from "@wealthfolio/ui";

import type { SpendingLabel } from "../types/label";

interface QuickLabelPopoverProps {
  trigger: React.ReactNode;
  labels: SpendingLabel[];
  selectedLabelIds: Set<string>;
  partialLabelIds: Set<string>;
  onToggle: (labelId: string, selected: boolean) => Promise<void> | void;
  onCreate: (name: string) => Promise<void> | void;
}

export function QuickLabelPopover({
  trigger,
  labels,
  selectedLabelIds,
  partialLabelIds,
  onToggle,
  onCreate,
}: QuickLabelPopoverProps) {
  const [open, setOpen] = useState(false);
  const [search, setSearch] = useState("");
  const normalizedSearch = search.trim().toLocaleLowerCase();
  const hasExactMatch = labels.some(
    (label) => label.name.trim().toLocaleLowerCase() === normalizedSearch,
  );

  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger asChild>{trigger}</PopoverTrigger>
      <PopoverContent className="w-[280px] p-0" align="start">
        <Command>
          <CommandInput placeholder="Search labels…" value={search} onValueChange={setSearch} />
          <CommandList>
            <CommandEmpty>No labels found.</CommandEmpty>
            <CommandGroup heading="Labels">
              {labels.map((label) => {
                const selected = selectedLabelIds.has(label.id);
                const partial = partialLabelIds.has(label.id);
                return (
                  <CommandItem
                    key={label.id}
                    value={label.name}
                    onSelect={() => void onToggle(label.id, selected)}
                  >
                    <span
                      className="h-2.5 w-2.5 shrink-0 rounded-full"
                      style={{ backgroundColor: label.color ?? "var(--muted-foreground)" }}
                    />
                    <span className="min-w-0 flex-1 truncate">{label.name}</span>
                    {partial ? (
                      <span className="text-muted-foreground text-[10px]">partial</span>
                    ) : selected ? (
                      <Icons.Check className="h-3.5 w-3.5" />
                    ) : null}
                  </CommandItem>
                );
              })}
            </CommandGroup>
            {normalizedSearch && !hasExactMatch && (
              <>
                <CommandSeparator />
                <CommandGroup>
                  <CommandItem
                    value={`create ${search}`}
                    onSelect={async () => {
                      await onCreate(search.trim());
                      setSearch("");
                    }}
                  >
                    <Icons.Plus className="mr-2 h-3.5 w-3.5" />
                    Create “{search.trim()}”
                  </CommandItem>
                </CommandGroup>
              </>
            )}
          </CommandList>
        </Command>
      </PopoverContent>
    </Popover>
  );
}
