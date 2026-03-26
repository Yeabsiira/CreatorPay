# Set contract IDs
$wallet_contract = "CARPRM7EXMC7FZZMTTM4CZTCN4EXGJVEQB2OENVK6PJNVVAM2DP2WQFH"
$battle_contract = "CAHGDA534C5HOYULQ37G6ZW4U74TIL7GXW27RU6ZNSK23IMLZK27ORUG"
$escrow_contract = "CCAYSSWOUXGGGYEDZRNXF775DCSL55MG6VYNNTLQ5GJJEIRHG44LR3LY"

# Set user addresses
$user = "GASWZRXSKCX4DG6CU4B5OP5NUN4A7W4JJ2HZ26MRCICCGZN4OPQ5TYCL"
$player2 = "GCFRU2N5CORLLEM56C4RZYRZ42N7LV453WUK2NY34DZJCT4O5V54CAQP"

# 1️⃣ Simulate a battle
Write-Output "Creating battle..."
stellar contract invoke --id $battle_contract --source-account user --network testnet -- create_battle --id 1 --creator1 $user --creator2 $player2

Write-Output "Getting winner..."
$winner = stellar contract invoke --id $battle_contract --source-account user --network testnet -- get_winner --id 1
Write-Output "Winner is: $winner"

# 2️⃣ Deposit winner reward into wallet
Write-Output "Depositing reward to wallet..."
stellar contract invoke --id $wallet_contract --source-account user --network testnet -- deposit --user $winner --amount 50

# 3️⃣ Check balances
Write-Output "USER_BALANCE:"
stellar contract invoke --id $wallet_contract --source-account user --network testnet -- get_balance --user $user
Write-Output "PLAYER2_BALANCE:"
stellar contract invoke --id $wallet_contract --source-account user --network testnet -- get_balance --user $player2

# 4️⃣ Move funds into escrow
Write-Output "Creating escrow..."
stellar contract invoke --id $escrow_contract --source-account user --network testnet -- create_escrow --id 1 --p1 $user --p2 $player2 --amount 100

Write-Output "Checking escrow..."
stellar contract invoke --id $escrow_contract --source-account user --network testnet -- get_escrow --id 1

# 5️⃣ Release escrow to winner
Write-Output "Releasing escrow to winner..."
stellar contract invoke --id $escrow_contract --source-account user --network testnet -- release --id 1 --winner $winner

# 6️⃣ Final balances
Write-Output "Final USER_BALANCE:"
stellar contract invoke --id $wallet_contract --source-account user --network testnet -- get_balance --user $user
Write-Output "Final PLAYER2_BALANCE:"
stellar contract invoke --id $wallet_contract --source-account user --network testnet -- get_balance --user $player2