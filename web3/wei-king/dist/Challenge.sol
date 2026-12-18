// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

contract Challenge {
    bool public unlocked;
    address public owner;

    constructor() payable {
        unlocked = false;
        owner = msg.sender;
    }

    modifier onlyOwner () {
        require(msg.sender == owner, "You must be the owner of the contract");
        _;
    }

    function unlock() external {
        require(address(this).balance == 0, "The contract must be empty to be unlocked");
        unlocked = true;
    }

    function withdraw() external onlyOwner {
        payable(owner).transfer(address(this).balance);
    }

    function isSolved() external view returns (bool) {
        return unlocked;
    }

    receive() external payable {
        require(msg.value > 0);
        owner = msg.sender;
    }
}