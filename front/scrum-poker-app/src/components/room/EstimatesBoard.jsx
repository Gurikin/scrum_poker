import React from 'react';

const EstimatesBoard = ({ estimates, currentUser, isShown }) => {
  return (
    <div className="estimates-board">
      <h3>Estimates</h3>
      <div className="estimates-grid">
        {Object.entries(estimates).map(([userName, estimate]) => (
          <div key={userName} className="estimate-card">
            <div className="user-name">{userName}</div>
            <div className={`estimate-value ${
              (isShown || userName === currentUser) ? '' : 'hidden'
            }`}>
              {(isShown || userName === currentUser) ? estimate : '?'}
            </div>
          </div>
        ))}
      </div>
    </div>
  );
};

export default EstimatesBoard;