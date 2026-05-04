import {
  StellarWalletsKit,
  WalletNetwork,
  FREIGHTER_ID,
  XBULL_ID,
  allowAllModules,
} from "@creit-tech/stellar-wallets-kit";

const NETWORK = (process.env.NEXT_PUBLIC_NETWORK ?? "testnet") as "testnet" | "mainnet";

export const walletsKit = new StellarWalletsKit({
  network: NETWORK === "mainnet" ? WalletNetwork.PUBLIC : WalletNetwork.TESTNET,
  selectedWalletId: FREIGHTER_ID,
  modules: allowAllModules(),
});

/** Open the wallet-selection modal. */
export function openWalletModal(onConnect: (address: string) => void): void {
  walletsKit.openModal({
    onWalletSelected: async (option) => {
      walletsKit.setWallet(option.id);
      const { address } = await walletsKit.getAddress();
      onConnect(address);
    },
  });
}

/** Sign a transaction XDR with the connected wallet. Returns signed XDR. */
export async function signTransaction(txXdr: string, address: string): Promise<string> {
  const { signedTxXdr } = await walletsKit.signTransaction(txXdr, {
    address,
    networkPassphrase: process.env.NEXT_PUBLIC_NETWORK_PASSPHRASE!,
  });
  return signedTxXdr;
}
