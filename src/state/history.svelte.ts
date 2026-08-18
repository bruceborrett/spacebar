export interface Command {
  id: string;
  description: string;
  execute(): void;
  undo(): void;
  redo(): void;
}

export class HistoryState {
  past = $state<Command[]>([]);
  future = $state<Command[]>([]);
  readonly maxDepth = 100;

  canUndo = $derived(this.past.length > 0);
  canRedo = $derived(this.future.length > 0);
  lastAction = $derived(this.past.length > 0 ? this.past[this.past.length - 1].description : null);
  undoStackLength = $derived(this.past.length);
  redoStackLength = $derived(this.future.length);

  execute(command: Command) {
    command.execute();
    this.past.push(command);
    if (this.past.length > this.maxDepth) {
      this.past.shift();
    }
    // Clear redo history when a new command is executed
    this.future = [];
  }

  undo() {
    const command = this.past.pop();
    if (command) {
      command.undo();
      this.future.push(command);
    }
  }

  redo() {
    const command = this.future.pop();
    if (command) {
      command.redo();
      this.past.push(command);
    }
  }

  clear() {
    this.past = [];
    this.future = [];
  }
}

export const history = new HistoryState();
