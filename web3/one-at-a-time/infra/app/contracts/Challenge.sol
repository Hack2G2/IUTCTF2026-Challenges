// SPDX-License-Identifier: MIT
pragma solidity ^0.6.12;

contract Challenge {
    bool public unlocked;
    mapping(address => uint256) public balances;

    constructor() public payable {
        unlocked = false;
        balances[msg.sender] = msg.value;
    }

    function balanceOf(address someone) public view returns (uint256 balance) {
        return balances[someone];
    }

    function unlock() external {
        require(address(this).balance == 0, "The contract must be empty to be unlocked");
        unlocked = true;
    }

    function withdraw(uint256 amount) external {
        if (balances[msg.sender] >= amount) {
            (bool success, ) = msg.sender.call{value: amount}("");
            require(success);
            balances[msg.sender] -= amount;
        } else {
            revert("You do not have enough money");
        }
    }

    function settle() payable external {
        require(msg.value > 0, "You need to send tokens");
        balances[msg.sender] += msg.value;
    }

    function isSolved() external view returns (bool) {
        return unlocked;
    }
}