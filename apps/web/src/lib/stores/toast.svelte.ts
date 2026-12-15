export type ToastTone = 'success' | 'error' | 'info';

interface ToastItem {
	id: number;
	message: string;
	tone: ToastTone;
}

class ToastStore {
	items = $state<ToastItem[]>([]);

	show(message: string, tone: ToastTone = 'success') {
		const id = Date.now() + Math.floor(Math.random() * 1000);
		this.items = [...this.items.slice(-2), { id, message, tone }];
		setTimeout(() => this.dismiss(id), 4000);
	}

	dismiss(id: number) {
		this.items = this.items.filter((t) => t.id !== id);
	}
}

export const toastStore = new ToastStore();
